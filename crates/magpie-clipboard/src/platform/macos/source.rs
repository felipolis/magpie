//! Which application a copy came from.
//!
//! An app may declare itself through `org.nspasteboard.source`; otherwise
//! the source is the frontmost application when the change is seen. Each
//! application's icon is rendered to PNG once and cached.

// Rendering an icon goes through two AppKit methods that objc2 marks
// `unsafe`: one takes a raw pointer, the other an untyped dictionary.
#![allow(unsafe_code)]

use std::collections::HashMap;

use magpie_core::{PngImage, SourceApp};
use objc2::AnyThread as _;
use objc2::rc::Retained;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSRunningApplication, NSWorkspace};
use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

/// The size icons are rendered at, in points. `AppKit` picks the icon
/// representation that best fits it on the main screen.
const ICON_SIDE: f64 = 64.0;

/// Who owned the pasteboard when it changed.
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
    /// The source of the current pasteboard content. `declared` is the
    /// bundle identifier from `org.nspasteboard.source`, honoured when that
    /// application is running.
    pub(super) fn origin(&mut self, declared: Option<&str>) -> Origin {
        let app = declared
            .and_then(running_application)
            .or_else(|| NSWorkspace::sharedWorkspace().frontmostApplication());
        let Some(app) = app else {
            return Origin::Application(None);
        };
        if u32::try_from(app.processIdentifier()).is_ok_and(|pid| pid == std::process::id()) {
            return Origin::Magpie;
        }
        Origin::Application(self.describe(&app))
    }

    fn describe(&mut self, app: &NSRunningApplication) -> Option<SourceApp> {
        let identity = app
            .bundleIdentifier()
            .or_else(|| app.bundleURL().and_then(|url| url.path()))
            .or_else(|| app.executableURL().and_then(|url| url.path()))?
            .to_string();
        let name = app
            .localizedName()
            .map_or_else(|| identity.clone(), |name| name.to_string());
        let icon = self
            .icons
            .entry(identity.clone())
            .or_insert_with(|| icon_png(app))
            .clone();
        Some(SourceApp {
            identity,
            name,
            icon,
        })
    }
}

/// The running application with `bundle_identifier`, if any.
fn running_application(bundle_identifier: &str) -> Option<Retained<NSRunningApplication>> {
    NSRunningApplication::runningApplicationsWithBundleIdentifier(&NSString::from_str(
        bundle_identifier,
    ))
    .iter()
    .next()
}

/// The application's icon, rendered at [`ICON_SIDE`] and encoded as PNG.
fn icon_png(app: &NSRunningApplication) -> Option<PngImage> {
    let icon = app.icon()?;
    let mut rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(ICON_SIDE, ICON_SIDE));
    // SAFETY: `rect` is a live, initialised `NSRect` for the whole call, and
    // AppKit documents a nil context and nil hints as allowed.
    let image = unsafe { icon.CGImageForProposedRect_context_hints(&raw mut rect, None, None) }?;
    let bitmap = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), &image);
    // SAFETY: an empty dictionary is a valid `properties` argument: it asks
    // for the PNG encoder's defaults.
    let png = unsafe {
        bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    PngImage::from_png(png.to_vec())
        .inspect_err(|error| tracing::debug!(%error, "an application icon could not be read"))
        .ok()
}
