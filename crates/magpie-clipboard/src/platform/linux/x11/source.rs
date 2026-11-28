//! Where an X11 copy came from.
//!
//! X11 does not record which application set a selection: the owner is
//! often a hidden helper window. Like the macOS backend, Magpie takes the
//! application whose window is active (EWMH `_NET_ACTIVE_WINDOW`), finds its
//! process from `_NET_WM_PID`, and identifies it by `/proc/<pid>/exe`. The
//! name is the window's `WM_CLASS` class and the icon its `_NET_WM_ICON`.
//!
//! This needs an EWMH window manager, and a client on the same machine: the
//! process id of a remote client names a local process at best. Either way
//! the source is then unknown rather than wrong, except for that rare remote
//! case.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use magpie_core::{PngImage, SourceApp};
use x11rb::NONE;
use x11rb::errors::ReplyError;
use x11rb::protocol::xproto::{Atom, AtomEnum, ConnectionExt as _, GetPropertyReply, Window};

use super::{Shared, WHOLE_PROPERTY};

/// The icon size Magpie prefers, in pixels: the smallest icon at least this
/// large is used, else the largest one.
const ICON_SIDE: u32 = 64;

/// Who owned the clipboard when it changed.
#[derive(Debug)]
pub(super) enum Origin {
    /// Magpie itself: the change must not be recorded.
    Magpie,
    /// Another application, when it can be told.
    Application(Option<SourceApp>),
}

/// Finds source applications, caching each one's icon.
#[derive(Debug, Default)]
pub(super) struct SourceApps {
    icons: HashMap<String, Option<PngImage>>,
}

impl SourceApps {
    /// The application whose window is active.
    pub(super) fn active(&mut self, shared: &Shared) -> Result<Origin, ReplyError> {
        let atoms = &shared.atoms;
        let Some(window) = first_value(&property(
            shared,
            shared.root,
            atoms._NET_ACTIVE_WINDOW,
            AtomEnum::WINDOW.into(),
        )?)
        .filter(|&window| window != NONE) else {
            return Ok(Origin::Application(None));
        };
        let Some(pid) = first_value(&property(
            shared,
            window,
            atoms._NET_WM_PID,
            AtomEnum::CARDINAL.into(),
        )?) else {
            return Ok(Origin::Application(None));
        };
        if pid == std::process::id() {
            return Ok(Origin::Magpie);
        }
        let Ok(executable) = fs::read_link(Path::new("/proc").join(pid.to_string()).join("exe"))
        else {
            return Ok(Origin::Application(None));
        };

        let identity = executable.to_string_lossy().into_owned();
        let class = property(
            shared,
            window,
            AtomEnum::WM_CLASS.into(),
            AtomEnum::STRING.into(),
        )?;
        let name = class_name(&class.value).unwrap_or_else(|| {
            executable.file_name().map_or_else(
                || identity.clone(),
                |name| name.to_string_lossy().into_owned(),
            )
        });
        let icon = if let Some(icon) = self.icons.get(&identity) {
            icon.clone()
        } else {
            let icon = window_icon(shared, window)?;
            self.icons.insert(identity.clone(), icon.clone());
            icon
        };
        Ok(Origin::Application(Some(SourceApp {
            identity,
            name,
            icon,
        })))
    }
}

fn property(
    shared: &Shared,
    window: Window,
    property: Atom,
    type_: Atom,
) -> Result<GetPropertyReply, ReplyError> {
    shared
        .connection
        .get_property(false, window, property, type_, 0, WHOLE_PROPERTY)?
        .reply()
}

fn first_value(reply: &GetPropertyReply) -> Option<u32> {
    reply.value32()?.next()
}

/// The class part of a `WM_CLASS` value: two NUL-terminated strings, the
/// instance name then the class name.
fn class_name(wm_class: &[u8]) -> Option<String> {
    let class = wm_class.split(|&byte| byte == 0).nth(1)?;
    (!class.is_empty()).then(|| String::from_utf8_lossy(class).into_owned())
}

/// The window's icon, as PNG, from `_NET_WM_ICON`.
fn window_icon(shared: &Shared, window: Window) -> Result<Option<PngImage>, ReplyError> {
    let reply = property(
        shared,
        window,
        shared.atoms._NET_WM_ICON,
        AtomEnum::CARDINAL.into(),
    )?;
    let Some(values) = reply.value32() else {
        return Ok(None);
    };
    let values: Vec<u32> = values.collect();
    let Some(icon) = best_icon(&values, ICON_SIDE) else {
        return Ok(None);
    };
    let rgba = icon
        .pixels
        .iter()
        .flat_map(|&pixel| argb_to_rgba(pixel))
        .collect();
    Ok(PngImage::from_rgba(icon.width, icon.height, rgba)
        .inspect_err(|error| tracing::debug!(%error, "a window icon could not be encoded"))
        .ok())
}

/// One image of a `_NET_WM_ICON` value.
#[derive(Debug, PartialEq, Eq)]
struct Icon<'a> {
    width: u32,
    height: u32,
    /// Non-premultiplied ARGB, row by row from the top.
    pixels: &'a [u32],
}

/// The images of a `_NET_WM_ICON` value: each is its width, its height,
/// then its pixels. A truncated image ends the list.
fn icons(mut values: &[u32]) -> impl Iterator<Item = Icon<'_>> {
    std::iter::from_fn(move || {
        let [width, height, rest @ ..] = values else {
            return None;
        };
        let count = usize::try_from(*width)
            .ok()?
            .checked_mul(usize::try_from(*height).ok()?)?;
        let pixels = rest.get(..count)?;
        let icon = Icon {
            width: *width,
            height: *height,
            pixels,
        };
        values = &rest[count..];
        Some(icon)
    })
}

/// The smallest icon at least `side` wide, else the largest one.
fn best_icon(values: &[u32], side: u32) -> Option<Icon<'_>> {
    icons(values)
        .filter(|icon| icon.width > 0 && icon.height > 0)
        .min_by_key(|icon| (icon.width < side, icon.width.abs_diff(side)))
}

fn argb_to_rgba(pixel: u32) -> [u8; 4] {
    let [alpha, red, green, blue] = pixel.to_be_bytes();
    [red, green, blue, alpha]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_class_is_the_second_wm_class_string() {
        assert_eq!(
            class_name(b"navigator\0Firefox\0").as_deref(),
            Some("Firefox")
        );
        assert_eq!(class_name(b"lonely\0"), None);
        assert_eq!(class_name(b""), None);
    }

    #[test]
    fn icons_are_split_and_a_truncated_one_is_dropped() {
        let values = [1, 1, 0xFF00_0000, 2, 1, 1, 2, 3, 3, 9];
        let found: Vec<(u32, u32)> = icons(&values)
            .map(|icon| (icon.width, icon.height))
            .collect();
        assert_eq!(found, [(1, 1), (2, 1)]);
    }

    #[test]
    fn the_smallest_icon_at_least_the_preferred_size_wins() {
        let mut values = Vec::new();
        for side in [16_u32, 128, 96, 48] {
            values.extend([side, 1]);
            values.extend(std::iter::repeat_n(
                0,
                usize::try_from(side).expect("small"),
            ));
        }
        assert_eq!(best_icon(&values, 64).map(|icon| icon.width), Some(96));
        assert_eq!(best_icon(&values, 256).map(|icon| icon.width), Some(128));
    }

    #[test]
    fn argb_becomes_rgba() {
        assert_eq!(argb_to_rgba(0x80_11_22_33), [0x11, 0x22, 0x33, 0x80]);
    }
}
