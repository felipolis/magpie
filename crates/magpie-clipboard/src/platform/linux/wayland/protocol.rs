//! The two data-control protocols, behind one interface.
//!
//! `ext-data-control-v1` is the standardised successor of
//! `wlr-data-control-unstable-v1`. The two are message-for-message identical,
//! so one macro implements event handling for both, and the enums below hide
//! which one the compositor offered.

use std::fs::File;
use std::io::Write;
use std::os::fd::{BorrowedFd, OwnedFd};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use wayland_client::globals::{GlobalList, GlobalListContents};
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_client::protocol::wl_seat::WlSeat;
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle, event_created_child};
use wayland_protocols::ext::data_control::v1::client as ext;
use wayland_protocols_wlr::data_control::v1::client as wlr;

use super::super::formats::Format;

/// The data-control version Magpie binds. Version 1 of either protocol has
/// everything Magpie uses; version 2 of the wlr protocol only adds the
/// primary selection, which Magpie ignores.
const DATA_CONTROL_VERSION: u32 = 1;

/// The name of the threads that send Magpie's clipboard content to the
/// applications pasting it.
const SEND_THREAD_NAME: &str = "magpie-clipboard-send";

/// What dispatching the watcher's queue found, for the watcher to act on.
#[derive(Debug, Default)]
pub(super) struct State {
    /// The newest clipboard content not read yet. Only the latest matters.
    pending: Option<Offer>,
    /// The compositor withdrew the data-control device.
    finished: bool,
}

impl State {
    /// Takes the newest clipboard offer, which the caller must destroy.
    pub(super) fn take_pending(&mut self) -> Option<Offer> {
        self.pending.take()
    }

    /// Drops the pending offer without reading it.
    pub(super) fn discard_pending(&mut self) {
        if let Some(offer) = self.pending.take() {
            offer.destroy();
        }
    }

    /// Whether data control was withdrawn, which ends watching.
    pub(super) const fn is_finished(&self) -> bool {
        self.finished
    }

    fn selection_changed(&mut self, offer: Option<Offer>) {
        self.discard_pending();
        self.pending = offer;
    }
}

/// The data-control device of one seat, with the manager that creates
/// clipboard sources for it.
#[derive(Debug, Clone)]
pub(super) enum DataControl {
    Ext {
        manager: ext::ext_data_control_manager_v1::ExtDataControlManagerV1,
        device: ext::ext_data_control_device_v1::ExtDataControlDeviceV1,
    },
    Wlr {
        manager: wlr::zwlr_data_control_manager_v1::ZwlrDataControlManagerV1,
        device: wlr::zwlr_data_control_device_v1::ZwlrDataControlDeviceV1,
    },
}

impl DataControl {
    /// Binds the standard protocol when offered, else the wlr one, and
    /// creates the device for `seat`. `None` when neither is offered.
    pub(super) fn bind(
        globals: &GlobalList,
        seat: &WlSeat,
        queue: &QueueHandle<State>,
    ) -> Option<Self> {
        let version = DATA_CONTROL_VERSION..=DATA_CONTROL_VERSION;
        if let Ok(manager) = globals
            .bind::<ext::ext_data_control_manager_v1::ExtDataControlManagerV1, _, _>(
                queue,
                version.clone(),
                (),
            )
        {
            let device = manager.get_data_device(seat, queue, ());
            return Some(Self::Ext { manager, device });
        }
        let manager = globals
            .bind::<wlr::zwlr_data_control_manager_v1::ZwlrDataControlManagerV1, _, _>(
                queue,
                version,
                (),
            )
            .ok()?;
        let device = manager.get_data_device(seat, queue, ());
        Some(Self::Wlr { manager, device })
    }

    /// Makes `formats` the clipboard content. The watcher's queue serves
    /// them to pasting applications until another copy replaces them.
    pub(super) fn set_selection(&self, queue: &QueueHandle<State>, formats: Vec<Format>) {
        let formats: Arc<[Format]> = formats.into();
        match self {
            Self::Ext { manager, device } => {
                let source = manager.create_data_source(queue, Arc::clone(&formats));
                for format in formats.iter() {
                    source.offer(format.mime_type.to_owned());
                }
                device.set_selection(Some(&source));
            }
            Self::Wlr { manager, device } => {
                let source = manager.create_data_source(queue, Arc::clone(&formats));
                for format in formats.iter() {
                    source.offer(format.mime_type.to_owned());
                }
                device.set_selection(Some(&source));
            }
        }
    }
}

/// Clipboard content another client offers.
#[derive(Debug)]
pub(super) enum Offer {
    Ext(ext::ext_data_control_offer_v1::ExtDataControlOfferV1),
    Wlr(wlr::zwlr_data_control_offer_v1::ZwlrDataControlOfferV1),
}

impl Offer {
    /// The MIME types offered.
    pub(super) fn mime_types(&self) -> Vec<String> {
        let types = match self {
            Self::Ext(offer) => offer.data::<OfferedTypes>(),
            Self::Wlr(offer) => offer.data::<OfferedTypes>(),
        };
        types.map(OfferedTypes::snapshot).unwrap_or_default()
    }

    /// Asks the offering client to write `mime_type` into `fd`.
    pub(super) fn receive(&self, mime_type: &str, fd: BorrowedFd<'_>) {
        match self {
            Self::Ext(offer) => offer.receive(mime_type.to_owned(), fd),
            Self::Wlr(offer) => offer.receive(mime_type.to_owned(), fd),
        }
    }

    pub(super) fn destroy(&self) {
        match self {
            Self::Ext(offer) => offer.destroy(),
            Self::Wlr(offer) => offer.destroy(),
        }
    }
}

/// The MIME types an offer announced, gathered as its events arrive.
#[derive(Debug, Default)]
struct OfferedTypes(Mutex<Vec<String>>);

impl OfferedTypes {
    fn push(&self, mime_type: String) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(mime_type);
    }

    fn snapshot(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

/// Writes one format to an application pasting Magpie's content.
///
/// The write runs on its own thread so that a slow reader never stalls the
/// watcher. A reader that closes early ends the write with an error, which
/// is expected (the process ignores `SIGPIPE`, as Rust programs do).
fn send(formats: &[Format], mime_type: &str, fd: OwnedFd) {
    let Some(format) = formats.iter().find(|format| format.mime_type == mime_type) else {
        tracing::debug!(
            mime_type,
            "a client asked for a format Magpie did not offer"
        );
        return;
    };
    let bytes = Arc::clone(&format.bytes);
    let spawned = thread::Builder::new()
        .name(SEND_THREAD_NAME.to_owned())
        .spawn(move || {
            if let Err(error) = File::from(fd).write_all(&bytes) {
                tracing::debug!(%error, "a pasting client stopped reading");
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "the clipboard content could not be sent");
    }
}

impl Dispatch<WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &WlRegistry,
        _: wayland_client::protocol::wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // The global list keeps itself up to date; Magpie binds only at start.
    }
}

impl Dispatch<WlSeat, ()> for State {
    fn event(
        _: &mut Self,
        _: &WlSeat,
        _: wayland_client::protocol::wl_seat::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        // Magpie only hands the seat to data control; its input capabilities
        // do not matter.
    }
}

/// Implements event handling for one data-control protocol, given its
/// client module, the `Offer` variant that wraps its offers, and its four
/// interfaces as `module::Type`.
macro_rules! dispatch_data_control {
    (
        $protocol:ident, $variant:ident,
        $manager_module:ident::$manager:ident,
        $device_module:ident::$device:ident,
        $offer_module:ident::$offer:ident,
        $source_module:ident::$source:ident $(,)?
    ) => {
        impl Dispatch<$protocol::$manager_module::$manager, ()> for State {
            fn event(
                _: &mut Self,
                _: &$protocol::$manager_module::$manager,
                _: $protocol::$manager_module::Event,
                _: &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                // The manager sends no events.
            }
        }

        impl Dispatch<$protocol::$device_module::$device, ()> for State {
            fn event(
                state: &mut Self,
                _: &$protocol::$device_module::$device,
                event: $protocol::$device_module::Event,
                _: &(),
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                match event {
                    $protocol::$device_module::Event::Selection { id } => {
                        state.selection_changed(id.map(Offer::$variant));
                    }
                    $protocol::$device_module::Event::PrimarySelection { id: Some(offer) } => {
                        offer.destroy();
                    }
                    $protocol::$device_module::Event::Finished => state.finished = true,
                    // A new offer announces its MIME types next; the
                    // selection event that follows says what it is for.
                    _ => {}
                }
            }

            event_created_child!(State, $protocol::$device_module::$device, [
                $protocol::$device_module::EVT_DATA_OFFER_OPCODE =>
                    ($protocol::$offer_module::$offer, OfferedTypes::default()),
            ]);
        }

        impl Dispatch<$protocol::$offer_module::$offer, OfferedTypes> for State {
            fn event(
                _: &mut Self,
                _: &$protocol::$offer_module::$offer,
                event: $protocol::$offer_module::Event,
                types: &OfferedTypes,
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                if let $protocol::$offer_module::Event::Offer { mime_type } = event {
                    types.push(mime_type);
                }
            }
        }

        impl Dispatch<$protocol::$source_module::$source, Arc<[Format]>> for State {
            fn event(
                _: &mut Self,
                source: &$protocol::$source_module::$source,
                event: $protocol::$source_module::Event,
                formats: &Arc<[Format]>,
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
                match event {
                    $protocol::$source_module::Event::Send { mime_type, fd } => {
                        send(formats, &mime_type, fd);
                    }
                    // Another copy replaced Magpie's content.
                    $protocol::$source_module::Event::Cancelled => source.destroy(),
                    _ => {}
                }
            }
        }
    };
}

dispatch_data_control!(
    ext,
    Ext,
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_device_v1::ExtDataControlDeviceV1,
    ext_data_control_offer_v1::ExtDataControlOfferV1,
    ext_data_control_source_v1::ExtDataControlSourceV1,
);

dispatch_data_control!(
    wlr,
    Wlr,
    zwlr_data_control_manager_v1::ZwlrDataControlManagerV1,
    zwlr_data_control_device_v1::ZwlrDataControlDeviceV1,
    zwlr_data_control_offer_v1::ZwlrDataControlOfferV1,
    zwlr_data_control_source_v1::ZwlrDataControlSourceV1,
);
