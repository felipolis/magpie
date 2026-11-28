//! The Wayland clipboard, through the data-control protocol.
//!
//! The watcher thread owns the event queue. It reads each new selection
//! after dispatching, and serves Magpie's own content when another client
//! pastes it. [`Backend::write`] runs on the caller's thread: Wayland proxies
//! are thread-safe, so it creates the data source there and the watcher's
//! queue receives the source's events.
//!
//! Wayland never says which client owns the selection, so captures carry no
//! source application.

mod protocol;

use std::io;
use std::os::fd::AsFd;
use std::time::Instant;

use magpie_core::{Capture, ClipboardContent};
use wayland_client::backend::WaylandError;
use wayland_client::globals::registry_queue_init;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{Connection, DispatchError, EventQueue, QueueHandle};

use self::protocol::{DataControl, Offer, State};
use super::TRANSFER_TIMEOUT;
use super::formats;
use super::watcher::{Readiness, StopSignal, WatcherThread};
use crate::{CaptureHandler, Error, Result};

/// The `wl_seat` version Magpie binds. Magpie only hands the seat to data
/// control, which any version allows.
const SEAT_VERSION: u32 = 1;

/// A compositor connection with data control bound, not yet watched.
#[derive(Debug)]
pub(super) struct Session {
    connection: Connection,
    queue: EventQueue<State>,
    state: State,
    control: DataControl,
}

impl Session {
    /// Connects to the compositor and binds data control for the first seat.
    /// `None` when Magpie does not run under Wayland or the compositor offers
    /// no data-control protocol.
    pub(super) fn connect() -> Option<Self> {
        let connection = Connection::connect_to_env()
            .inspect_err(|error| tracing::debug!(%error, "no Wayland compositor"))
            .ok()?;
        let (globals, mut queue) = registry_queue_init::<State>(&connection)
            .inspect_err(|error| tracing::warn!(%error, "the Wayland globals could not be listed"))
            .ok()?;
        let handle = queue.handle();
        let seat: WlSeat = globals
            .bind(&handle, SEAT_VERSION..=SEAT_VERSION, ())
            .inspect_err(|error| tracing::warn!(%error, "the compositor has no seat"))
            .ok()?;
        let Some(control) = DataControl::bind(&globals, &seat, &handle) else {
            tracing::info!("the compositor offers no data-control protocol; trying X11");
            return None;
        };

        let mut state = State::default();
        // The compositor announces the current selection at once. That
        // content predates watching, so it is not reported.
        queue
            .roundtrip(&mut state)
            .inspect_err(|error| tracing::warn!(%error, "the compositor did not answer"))
            .ok()?;
        state.discard_pending();
        Some(Self {
            connection,
            queue,
            state,
            control,
        })
    }
}

/// Watches the Wayland clipboard. Dropping it stops the watcher thread.
#[derive(Debug)]
pub(super) struct Backend {
    connection: Connection,
    control: DataControl,
    queue: QueueHandle<State>,
    /// Held for its `Drop`, which stops and joins the watcher thread.
    _watcher: WatcherThread,
}

impl Backend {
    pub(super) fn start(session: Session, on_capture: CaptureHandler) -> Result<Self> {
        let Session {
            connection,
            queue,
            state,
            control,
        } = session;
        let handle = queue.handle();
        let watcher = WatcherThread::spawn({
            let connection = connection.clone();
            move |stop| {
                Watcher {
                    connection,
                    queue,
                    state,
                    on_capture,
                    stop,
                }
                .run();
            }
        })?;
        Ok(Self {
            connection,
            control,
            queue: handle,
            _watcher: watcher,
        })
    }

    pub(super) fn write(&self, content: &ClipboardContent) -> Result<()> {
        self.control
            .set_selection(&self.queue, formats::formats_for(content));
        self.connection
            .flush()
            .map_err(|error| Error::Access(format!("the compositor connection failed: {error}")))
    }
}

/// Why watching ended.
#[derive(Debug, thiserror::Error)]
enum WatchError {
    #[error(transparent)]
    Dispatch(#[from] DispatchError),
    #[error(transparent)]
    Connection(#[from] WaylandError),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("the compositor withdrew clipboard access")]
    Finished,
}

/// The watcher thread's side of the connection.
struct Watcher {
    connection: Connection,
    queue: EventQueue<State>,
    state: State,
    on_capture: CaptureHandler,
    stop: StopSignal,
}

impl Watcher {
    fn run(mut self) {
        if let Err(error) = self.watch() {
            tracing::error!(%error, "the clipboard is no longer watched");
        }
    }

    /// Dispatches events until the backend is dropped.
    fn watch(&mut self) -> std::result::Result<(), WatchError> {
        loop {
            self.queue.dispatch_pending(&mut self.state)?;
            if self.state.is_finished() {
                return Err(WatchError::Finished);
            }
            if let Some(offer) = self.state.take_pending() {
                self.capture(&offer);
                offer.destroy();
            }
            self.queue.flush()?;

            // `None` means events are already queued: dispatch them first.
            let Some(guard) = self.queue.prepare_read() else {
                continue;
            };
            match self.stop.wait(guard.connection_fd(), None)? {
                Readiness::Stopped => return Ok(()),
                Readiness::TimedOut => {}
                Readiness::Readable => match guard.read() {
                    Ok(_) => {}
                    Err(WaylandError::Io(error)) if error.kind() == io::ErrorKind::WouldBlock => {}
                    Err(error) => return Err(error.into()),
                },
            }
        }
    }

    /// Reads `offer` and reports it, unless it must not be recorded.
    fn capture(&self, offer: &Offer) {
        let offered = offer.mime_types();
        if let Some(content) =
            formats::read_offer(&offered, |mime_type| self.receive(offer, mime_type))
        {
            (self.on_capture)(Capture {
                content,
                source: None,
            });
        }
    }

    /// Transfers one format of `offer`, or `None` when it fails.
    fn receive(&self, offer: &Offer, mime_type: &str) -> Option<Vec<u8>> {
        let (reader, writer) = io::pipe()
            .inspect_err(|error| tracing::warn!(%error, "no pipe for a clipboard transfer"))
            .ok()?;
        offer.receive(mime_type, writer.as_fd());
        // The request carries its own copy of the descriptor; the offering
        // client closing its copy is what ends the transfer.
        drop(writer);
        if let Err(error) = self.connection.flush() {
            tracing::warn!(%error, mime_type, "the clipboard transfer could not be requested");
            return None;
        }
        match self
            .stop
            .read_to_end(reader, Instant::now() + TRANSFER_TIMEOUT)
        {
            Ok(Some(bytes)) => Some(bytes),
            Ok(None) => {
                tracing::warn!(mime_type, "the clipboard transfer was abandoned");
                None
            }
            Err(error) => {
                tracing::warn!(%error, mime_type, "the clipboard transfer failed");
                None
            }
        }
    }
}

impl std::fmt::Debug for Watcher {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Watcher")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}
