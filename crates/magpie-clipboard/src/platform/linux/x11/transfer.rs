//! Serving Magpie's clipboard content to X11 clients that paste it.
//!
//! Content small enough for one property is written at once. Larger content
//! goes through ICCCM's INCR protocol: Magpie announces the size, then writes
//! one chunk each time the requestor deletes the property, and ends with an
//! empty chunk.

use std::iter;
use std::sync::{Arc, PoisonError};
use std::time::Instant;

use x11rb::NONE;
use x11rb::connection::RequestConnection;
use x11rb::errors::ConnectionError;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ChangeWindowAttributesAux, ConnectionExt as _, EventMask, PropMode,
    SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, SelectionRequestEvent, Window,
};
use x11rb::wrapper::ConnectionExt as _;

use super::super::TRANSFER_TIMEOUT;
use super::Shared;

/// The largest property Magpie writes in one piece. Some clients read
/// selection properties in small pieces or reject huge ones, so content
/// above this goes through INCR even when the server would accept more.
const MAX_PROPERTY_BYTES: usize = 256 * 1024;

/// Room for a `ChangeProperty` request's own fields (24 bytes, 28 with
/// BIG-REQUESTS) when sizing chunks against the server's request limit.
const CHANGE_PROPERTY_HEADER_BYTES: usize = 32;

/// One format of the content Magpie owns, under its target atom.
#[derive(Debug, Clone)]
pub(super) struct OwnedTarget {
    pub(super) atom: Atom,
    pub(super) bytes: Arc<[u8]>,
}

/// INCR transfers in progress.
#[derive(Debug, Default)]
pub(super) struct Outgoing {
    transfers: Vec<IncrementalTransfer>,
}

/// Content sent to one requestor property, chunk by chunk.
#[derive(Debug)]
struct IncrementalTransfer {
    requestor: Window,
    property: Atom,
    target: Atom,
    bytes: Arc<[u8]>,
    sent: usize,
    /// When the requestor is considered gone if it has not asked for more.
    deadline: Instant,
}

impl Outgoing {
    /// Answers a client asking for the clipboard content.
    pub(super) fn answer(
        &mut self,
        shared: &Shared,
        request: &SelectionRequestEvent,
    ) -> Result<(), ConnectionError> {
        // ICCCM: clients predating it name no property; use the target's.
        let property = if request.property == NONE {
            request.target
        } else {
            request.property
        };
        let accepted = request.selection == shared.atoms.CLIPBOARD
            && request.owner == shared.window
            && self.put(shared, request, property)?;
        let notify = SelectionNotifyEvent {
            response_type: SELECTION_NOTIFY_EVENT,
            sequence: 0,
            time: request.time,
            requestor: request.requestor,
            selection: request.selection,
            target: request.target,
            property: if accepted { property } else { NONE },
        };
        shared
            .connection
            .send_event(false, request.requestor, EventMask::NO_EVENT, notify)?;
        Ok(())
    }

    /// Sends the next chunk when a requestor deleted a property that an INCR
    /// transfer writes to.
    pub(super) fn property_deleted(
        &mut self,
        shared: &Shared,
        window: Window,
        property: Atom,
    ) -> Result<(), ConnectionError> {
        let Some(index) = self
            .transfers
            .iter()
            .position(|transfer| transfer.requestor == window && transfer.property == property)
        else {
            return Ok(());
        };
        let transfer = &mut self.transfers[index];
        let end = transfer
            .bytes
            .len()
            .min(transfer.sent + chunk_size(&shared.connection));
        let chunk = &transfer.bytes[transfer.sent..end];
        shared.connection.change_property8(
            PropMode::REPLACE,
            window,
            property,
            transfer.target,
            chunk,
        )?;
        if chunk.is_empty() {
            let finished = self.transfers.swap_remove(index);
            self.stop_watching(shared, finished.requestor)?;
        } else {
            transfer.sent = end;
            transfer.deadline = Instant::now() + TRANSFER_TIMEOUT;
        }
        Ok(())
    }

    /// When the oldest pending transfer times out, if any.
    pub(super) fn next_deadline(&self) -> Option<Instant> {
        self.transfers
            .iter()
            .map(|transfer| transfer.deadline)
            .min()
    }

    /// Abandons transfers whose requestor stopped asking for chunks.
    pub(super) fn expire(&mut self, shared: &Shared, now: Instant) -> Result<(), ConnectionError> {
        let (expired, active) = self
            .transfers
            .drain(..)
            .partition::<Vec<_>, _>(|transfer| transfer.deadline <= now);
        self.transfers = active;
        for transfer in expired {
            tracing::debug!(
                requestor = transfer.requestor,
                "an X11 client abandoned a paste"
            );
            self.stop_watching(shared, transfer.requestor)?;
        }
        Ok(())
    }

    /// Writes the answer to `request` into `property`. Returns whether the
    /// request could be answered.
    fn put(
        &mut self,
        shared: &Shared,
        request: &SelectionRequestEvent,
        property: Atom,
    ) -> Result<bool, ConnectionError> {
        let connection = &shared.connection;
        let owned = shared.owned.lock().unwrap_or_else(PoisonError::into_inner);
        if request.target == shared.atoms.TARGETS {
            let targets: Vec<Atom> = iter::once(shared.atoms.TARGETS)
                .chain(owned.iter().map(|target| target.atom))
                .collect();
            connection.change_property32(
                PropMode::REPLACE,
                request.requestor,
                property,
                AtomEnum::ATOM,
                &targets,
            )?;
            return Ok(true);
        }

        let Some(target) = owned.iter().find(|target| target.atom == request.target) else {
            return Ok(false);
        };
        if target.bytes.len() <= chunk_size(connection) {
            connection.change_property8(
                PropMode::REPLACE,
                request.requestor,
                property,
                target.atom,
                &target.bytes,
            )?;
            return Ok(true);
        }

        // The requestor deleting the INCR property asks for the first chunk,
        // so Magpie must see its property changes from now on.
        connection.change_window_attributes(
            request.requestor,
            &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE),
        )?;
        // ICCCM lets the announced size be a lower bound.
        let size = u32::try_from(target.bytes.len()).unwrap_or(u32::MAX);
        connection.change_property32(
            PropMode::REPLACE,
            request.requestor,
            property,
            shared.atoms.INCR,
            &[size],
        )?;
        self.transfers.push(IncrementalTransfer {
            requestor: request.requestor,
            property,
            target: target.atom,
            bytes: Arc::clone(&target.bytes),
            sent: 0,
            deadline: Instant::now() + TRANSFER_TIMEOUT,
        });
        Ok(true)
    }

    /// Stops receiving property changes of `requestor` once no transfer to
    /// it remains. Event masks are per client, so the requestor's own
    /// selection of events is untouched.
    fn stop_watching(&self, shared: &Shared, requestor: Window) -> Result<(), ConnectionError> {
        if self
            .transfers
            .iter()
            .all(|transfer| transfer.requestor != requestor)
        {
            shared.connection.change_window_attributes(
                requestor,
                &ChangeWindowAttributesAux::new().event_mask(EventMask::NO_EVENT),
            )?;
        }
        Ok(())
    }
}

/// The most content one property write may carry on this connection.
fn chunk_size(connection: &impl RequestConnection) -> usize {
    connection
        .maximum_request_bytes()
        .saturating_sub(CHANGE_PROPERTY_HEADER_BYTES)
        .min(MAX_PROPERTY_BYTES)
}
