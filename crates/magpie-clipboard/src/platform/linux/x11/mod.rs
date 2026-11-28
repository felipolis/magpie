//! The X11 clipboard: `XFixes` reports each new owner of the `CLIPBOARD`
//! selection, and ICCCM selection transfers read and serve its content.
//!
//! Magpie owns a hidden window. Content is read by converting the selection
//! into a property of that window, and Magpie's own content is served from
//! it to pasting clients. Large transfers use the INCR protocol both ways.
//! When serving, Magpie answers `TARGETS` and the formats it wrote; `MULTIPLE`
//! and `TIMESTAMP` are refused, which ICCCM allows and which clients handle by
//! asking for one format at a time.
//!
//! The source application is the one whose window is active when the owner
//! changes (see [`source`]).

mod source;
mod transfer;

use std::collections::HashMap;
use std::os::fd::AsFd;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use magpie_core::{Capture, ClipboardContent};
use x11rb::connection::{Connection, RequestConnection as _};
use x11rb::errors::{ConnectionError, ReplyError};
use x11rb::protocol::Event;
use x11rb::protocol::xfixes::{self, ConnectionExt as _, SelectionEventMask};
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConnectionExt as _, CreateWindowAux, EventMask, Property,
    Timestamp, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;
use x11rb::{COPY_DEPTH_FROM_PARENT, COPY_FROM_PARENT, CURRENT_TIME, NONE, atom_manager};

use self::source::{Origin, SourceApps};
use self::transfer::{Outgoing, OwnedTarget};
use super::TRANSFER_TIMEOUT;
use super::formats;
use super::watcher::{Readiness, StopSignal, WatcherThread};
use crate::{CaptureHandler, Error, Result};

/// The `XFixes` version Magpie asks for. Selection notification, the only
/// `XFixes` feature Magpie uses, is part of version 1.0.
const XFIXES_VERSION: (u32, u32) = (1, 0);

/// Width and height of Magpie's hidden window. It is never mapped, but an
/// X11 window cannot be smaller than one pixel.
const WINDOW_SIDE: u16 = 1;

/// A `GetProperty` length (in 32-bit units) that reads a property whole.
const WHOLE_PROPERTY: u32 = u32::MAX;

/// The format of `ClientMessage` data made of 32-bit values.
const CLIENT_MESSAGE_FORMAT_32: u8 = 32;

atom_manager! {
    /// The atoms Magpie uses, interned once at start.
    Atoms: AtomsCookie {
        CLIPBOARD,
        TARGETS,
        INCR,
        MAGPIE_TRANSFER,
        MAGPIE_WAKE,
        _NET_ACTIVE_WINDOW,
        _NET_WM_PID,
        _NET_WM_ICON,
    }
}

/// What the backend and its watcher thread share.
#[derive(Debug)]
struct Shared {
    connection: RustConnection,
    root: Window,
    /// Magpie's hidden window: it owns the selection Magpie writes and
    /// receives the content Magpie reads, in its `MAGPIE_TRANSFER` property.
    window: Window,
    atoms: Atoms,
    /// The formats of the content Magpie last wrote. They are kept until the
    /// next write: X11 only sends requests to the current owner, so formats
    /// of a selection Magpie lost are never served.
    owned: Mutex<Vec<OwnedTarget>>,
}

impl Shared {
    fn connect() -> Result<Self> {
        let (connection, screen) = x11rb::connect(None).map_err(watch_error)?;
        let root = connection
            .setup()
            .roots
            .get(screen)
            .ok_or_else(|| Error::Watch("the X11 screen does not exist".to_owned()))?
            .root;
        if connection
            .extension_information(xfixes::X11_EXTENSION_NAME)
            .map_err(watch_error)?
            .is_none()
        {
            return Err(Error::Watch(
                "the X server lacks the XFixes extension".to_owned(),
            ));
        }
        let (major, minor) = XFIXES_VERSION;
        connection
            .xfixes_query_version(major, minor)
            .map_err(watch_error)?
            .reply()
            .map_err(watch_error)?;
        let atoms = Atoms::new(&connection)
            .map_err(watch_error)?
            .reply()
            .map_err(watch_error)?;

        let window = connection.generate_id().map_err(watch_error)?;
        connection
            .create_window(
                COPY_DEPTH_FROM_PARENT,
                window,
                root,
                0,
                0,
                WINDOW_SIDE,
                WINDOW_SIDE,
                0,
                WindowClass::INPUT_ONLY,
                COPY_FROM_PARENT,
                &CreateWindowAux::new().event_mask(EventMask::PROPERTY_CHANGE),
            )
            .map_err(watch_error)?
            .check()
            .map_err(watch_error)?;
        connection
            .xfixes_select_selection_input(
                window,
                atoms.CLIPBOARD,
                SelectionEventMask::SET_SELECTION_OWNER,
            )
            .map_err(watch_error)?
            .check()
            .map_err(watch_error)?;

        Ok(Self {
            connection,
            root,
            window,
            atoms,
            owned: Mutex::default(),
        })
    }

    /// Makes `content` the clipboard content, owned by Magpie's window.
    ///
    /// Magpie has no input event timestamp when someone picks a clip, so the
    /// ownership is taken at `CurrentTime`, as toolkits do in that case.
    fn take_ownership(&self, content: &ClipboardContent) -> std::result::Result<bool, ReplyError> {
        let formats = formats::formats_for(content);
        let cookies = formats
            .iter()
            .map(|format| {
                self.connection
                    .intern_atom(false, format.mime_type.as_bytes())
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let targets = cookies
            .into_iter()
            .zip(formats)
            .map(|(cookie, format)| {
                Ok(OwnedTarget {
                    atom: cookie.reply()?.atom,
                    bytes: format.bytes,
                })
            })
            .collect::<std::result::Result<Vec<_>, ReplyError>>()?;
        *self.owned.lock().unwrap_or_else(PoisonError::into_inner) = targets;

        self.connection
            .set_selection_owner(self.window, self.atoms.CLIPBOARD, CURRENT_TIME)?;
        let owner = self
            .connection
            .get_selection_owner(self.atoms.CLIPBOARD)?
            .reply()?
            .owner;
        self.wake_watcher()?;
        Ok(owner == self.window)
    }

    /// Sends an event to Magpie's own window.
    ///
    /// Waiting for a reply on another thread reads the socket, which can
    /// queue events the watcher, blocked in `poll`, would not notice. This
    /// event arrives after those, so the watcher wakes and handles them all.
    fn wake_watcher(&self) -> std::result::Result<(), ConnectionError> {
        let wake = ClientMessageEvent::new(
            CLIENT_MESSAGE_FORMAT_32,
            self.window,
            self.atoms.MAGPIE_WAKE,
            [0_u32; 5],
        );
        self.connection
            .send_event(false, self.window, EventMask::NO_EVENT, wake)?;
        self.connection.flush()
    }
}

fn watch_error(error: impl std::fmt::Display) -> Error {
    Error::Watch(error.to_string())
}

/// Watches the X11 clipboard. Dropping it stops the watcher thread.
#[derive(Debug)]
pub(super) struct Backend {
    shared: Arc<Shared>,
    /// Held for its `Drop`, which stops and joins the watcher thread.
    _watcher: WatcherThread,
}

impl Backend {
    pub(super) fn start(on_capture: CaptureHandler) -> Result<Self> {
        let shared = Arc::new(Shared::connect()?);
        let watcher = WatcherThread::spawn({
            let shared = Arc::clone(&shared);
            move |stop| Watcher::new(shared, on_capture, stop).run()
        })?;
        Ok(Self {
            shared,
            _watcher: watcher,
        })
    }

    pub(super) fn write(&self, content: &ClipboardContent) -> Result<()> {
        match self.shared.take_ownership(content) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Error::Access(
                "another X11 client kept the clipboard".to_owned(),
            )),
            Err(error) => Err(Error::Access(error.to_string())),
        }
    }
}

/// What waiting for an event ended with.
#[derive(Debug)]
enum Next {
    Event(Event),
    Stopped,
    TimedOut,
}

/// The watcher thread's side of the connection.
struct Watcher {
    shared: Arc<Shared>,
    on_capture: CaptureHandler,
    stop: StopSignal,
    outgoing: Outgoing,
    sources: SourceApps,
    /// Names of the atoms seen in `TARGETS` lists, to spare a round trip per
    /// atom on every copy.
    atom_names: HashMap<Atom, String>,
    /// The server time of the newest owner change not read yet.
    pending_change: Option<Timestamp>,
}

impl Watcher {
    fn new(shared: Arc<Shared>, on_capture: CaptureHandler, stop: StopSignal) -> Self {
        Self {
            shared,
            on_capture,
            stop,
            outgoing: Outgoing::default(),
            sources: SourceApps::default(),
            atom_names: HashMap::new(),
            pending_change: None,
        }
    }

    fn run(mut self) {
        if let Err(error) = self.watch() {
            tracing::error!(%error, "the clipboard is no longer watched");
        }
    }

    /// Handles events until the backend is dropped or the connection fails.
    fn watch(&mut self) -> std::result::Result<(), ConnectionError> {
        loop {
            match self.next_event(self.outgoing.next_deadline())? {
                Next::Event(event) => self.handle(event)?,
                Next::Stopped => return Ok(()),
                Next::TimedOut => self.outgoing.expire(&self.shared, Instant::now())?,
            }
            if let Some(time) = self.pending_change.take() {
                match self.capture(time) {
                    Ok(()) => {}
                    Err(ReplyError::ConnectionError(error)) => return Err(error),
                    Err(error) => tracing::warn!(%error, "the clipboard could not be read"),
                }
            }
        }
    }

    /// The next event, waiting at most until `deadline` (`None`: no limit).
    fn next_event(&self, deadline: Option<Instant>) -> std::result::Result<Next, ConnectionError> {
        let connection = &self.shared.connection;
        loop {
            if let Some(event) = connection.poll_for_event()? {
                return Ok(Next::Event(event));
            }
            connection.flush()?;
            match self.stop.wait(connection.stream().as_fd(), deadline)? {
                Readiness::Readable => {}
                Readiness::Stopped => return Ok(Next::Stopped),
                Readiness::TimedOut => return Ok(Next::TimedOut),
            }
        }
    }

    fn handle(&mut self, event: Event) -> std::result::Result<(), ConnectionError> {
        let atoms = self.shared.atoms;
        match event {
            Event::XfixesSelectionNotify(change)
                if change.selection == atoms.CLIPBOARD
                    && change.owner != self.shared.window
                    && change.owner != NONE =>
            {
                self.pending_change = Some(change.timestamp);
            }
            Event::SelectionRequest(request) => self.outgoing.answer(&self.shared, &request)?,
            Event::PropertyNotify(notify) if notify.state == Property::DELETE => {
                self.outgoing
                    .property_deleted(&self.shared, notify.window, notify.atom)?;
            }
            Event::Error(error) => tracing::debug!(?error, "an X11 request failed"),
            _ => {}
        }
        Ok(())
    }

    /// Reads the clipboard after its owner changed at `time`, and reports it
    /// unless it must not be recorded.
    fn capture(&mut self, time: Timestamp) -> std::result::Result<(), ReplyError> {
        let source = match self.sources.active(&self.shared) {
            Ok(Origin::Magpie) => return Ok(()),
            Ok(Origin::Application(source)) => source,
            Err(ReplyError::ConnectionError(error)) => return Err(error.into()),
            Err(error) => {
                tracing::debug!(%error, "the source application could not be found");
                None
            }
        };

        let Some(list) = self.convert(self.shared.atoms.TARGETS, time)? else {
            return Ok(());
        };
        let (pairs, _) = list.as_chunks::<4>();
        let targets: Vec<Atom> = pairs
            .iter()
            .map(|&pair| Atom::from_ne_bytes(pair))
            .collect();
        let by_name = self.name_atoms(&targets)?;
        let offered: Vec<String> = by_name.keys().cloned().collect();

        let content = formats::read_offer(&offered, |name| {
            let target = *by_name.get(name)?;
            self.convert(target, time)
                .inspect_err(
                    |error| tracing::warn!(%error, name, "a clipboard format could not be read"),
                )
                .ok()
                .flatten()
        });
        if let Some(content) = content {
            (self.on_capture)(Capture { content, source });
        }
        Ok(())
    }

    /// The names of `atoms`, mapped back to the atoms.
    fn name_atoms(
        &mut self,
        atoms: &[Atom],
    ) -> std::result::Result<HashMap<String, Atom>, ReplyError> {
        let connection = &self.shared.connection;
        let unknown: Vec<Atom> = atoms
            .iter()
            .copied()
            .filter(|atom| !self.atom_names.contains_key(atom))
            .collect();
        let cookies = unknown
            .iter()
            .map(|&atom| connection.get_atom_name(atom))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        for (atom, cookie) in unknown.into_iter().zip(cookies) {
            let name = String::from_utf8_lossy(&cookie.reply()?.name).into_owned();
            self.atom_names.insert(atom, name);
        }
        Ok(atoms
            .iter()
            .filter_map(|atom| Some((self.atom_names.get(atom)?.clone(), *atom)))
            .collect())
    }

    /// Asks the owner to convert the clipboard to `target`, and transfers
    /// the result. `None` when the owner refuses, does not answer in time,
    /// or the backend is dropped.
    fn convert(
        &mut self,
        target: Atom,
        time: Timestamp,
    ) -> std::result::Result<Option<Vec<u8>>, ReplyError> {
        let shared = Arc::clone(&self.shared);
        let (connection, window, atoms) = (&shared.connection, shared.window, shared.atoms);
        connection.delete_property(window, atoms.MAGPIE_TRANSFER)?;
        connection.convert_selection(
            window,
            atoms.CLIPBOARD,
            target,
            atoms.MAGPIE_TRANSFER,
            time,
        )?;

        let answered = self.wait_for(|event| {
            matches!(event, Event::SelectionNotify(notify)
                if notify.requestor == window && notify.selection == atoms.CLIPBOARD && notify.target == target)
        })?;
        let Some(Event::SelectionNotify(notify)) = answered else {
            return Ok(None);
        };
        if notify.property == NONE {
            return Ok(None);
        }

        let reply = connection
            .get_property(
                true,
                window,
                atoms.MAGPIE_TRANSFER,
                AtomEnum::ANY,
                0,
                WHOLE_PROPERTY,
            )?
            .reply()?;
        if reply.type_ != atoms.INCR {
            return Ok(Some(reply.value));
        }

        // Deleting the INCR property (above) asked for the first chunk. Each
        // chunk arrives as a new value of the property; an empty one ends it.
        let mut bytes = Vec::new();
        loop {
            let chunk_arrived = self.wait_for(|event| {
                matches!(event, Event::PropertyNotify(notify)
                    if notify.window == window
                        && notify.atom == atoms.MAGPIE_TRANSFER
                        && notify.state == Property::NEW_VALUE)
            })?;
            if chunk_arrived.is_none() {
                return Ok(None);
            }
            let chunk = connection
                .get_property(
                    true,
                    window,
                    atoms.MAGPIE_TRANSFER,
                    AtomEnum::ANY,
                    0,
                    WHOLE_PROPERTY,
                )?
                .reply()?;
            if chunk.value.is_empty() {
                return Ok(Some(bytes));
            }
            bytes.extend_from_slice(&chunk.value);
        }
    }

    /// Handles events until one matches `awaited`, which is returned. `None`
    /// when [`TRANSFER_TIMEOUT`] passes first or the backend is dropped.
    fn wait_for(
        &mut self,
        awaited: impl Fn(&Event) -> bool,
    ) -> std::result::Result<Option<Event>, ConnectionError> {
        let deadline = Instant::now() + TRANSFER_TIMEOUT;
        loop {
            match self.next_event(Some(deadline))? {
                Next::Event(event) if awaited(&event) => return Ok(Some(event)),
                Next::Event(event) => self.handle(event)?,
                Next::Stopped | Next::TimedOut => return Ok(None),
            }
        }
    }
}

impl std::fmt::Debug for Watcher {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Watcher")
            .field("shared", &self.shared)
            .field("outgoing", &self.outgoing)
            .field("pending_change", &self.pending_change)
            .finish_non_exhaustive()
    }
}
