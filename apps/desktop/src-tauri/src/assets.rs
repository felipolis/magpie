//! The `magpie:` protocol, which serves images to the interface without
//! sending them through IPC as text:
//!
//! - `clips/{id}/image`: the full image of a clip;
//! - `clips/{id}/thumbnail`: the list-sized image of a clip;
//! - `sources/{id}/icon`: the icon of a source application.

use std::borrow::Cow;

use magpie_core::{ClipId, SourceId};
use percent_encoding::percent_decode_str;
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager, UriSchemeContext, UriSchemeResponder, Wry};

use crate::state::HistoryState;

/// Mirrored in `src/lib/ipc/assets.ts`.
pub(crate) const SCHEME: &str = "magpie";
const PNG: &str = "image/png";
/// Clip ids are never reused, so a clip's image never changes.
const IMMUTABLE: &str = "max-age=31536000, immutable";
/// Application icons are refreshed when an application is seen again.
const REVALIDATE: &str = "no-cache";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asset {
    ClipImage(ClipId),
    ClipThumbnail(ClipId),
    SourceIcon(SourceId),
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the signature Tauri requires for protocol handlers"
)]
pub(crate) fn handle(
    context: UriSchemeContext<'_, Wry>,
    request: Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    let app = context.app_handle().clone();
    // Reading images may wait for the history lock: keep it off the
    // webview's thread.
    tauri::async_runtime::spawn_blocking(move || {
        responder.respond(response(&app, request.uri().path()));
    });
}

fn response(app: &AppHandle, path: &str) -> Response<Vec<u8>> {
    let Some(asset) = parse(path) else {
        return status(StatusCode::NOT_FOUND);
    };
    let history = app.state::<HistoryState>();
    let (image, cache) = {
        let history = history.lock();
        match asset {
            Asset::ClipImage(id) => (history.image(id), IMMUTABLE),
            Asset::ClipThumbnail(id) => (history.thumbnail(id), IMMUTABLE),
            Asset::SourceIcon(id) => (history.source_icon(id), REVALIDATE),
        }
    };
    match image {
        Ok(Some(bytes)) => Response::builder()
            .header(header::CONTENT_TYPE, PNG)
            .header(header::CACHE_CONTROL, cache)
            .body(bytes)
            .unwrap_or_else(|error| {
                tracing::error!(%error, "an image response could not be built");
                status(StatusCode::INTERNAL_SERVER_ERROR)
            }),
        Ok(None) | Err(magpie_core::Error::ClipNotFound(_)) => status(StatusCode::NOT_FOUND),
        Err(error) => {
            tracing::error!(%error, ?asset, "an image could not be read");
            status(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Reads an asset path. The interface builds it with `convertFileSrc`,
/// which percent-encodes the slashes.
fn parse(path: &str) -> Option<Asset> {
    let decoded: Cow<'_, str> = percent_decode_str(path).decode_utf8().ok()?;
    let mut segments = decoded.trim_start_matches('/').split('/');
    let asset = match (segments.next()?, segments.next()?, segments.next()?) {
        ("clips", id, "image") => Asset::ClipImage(ClipId::new(id.parse().ok()?)),
        ("clips", id, "thumbnail") => Asset::ClipThumbnail(ClipId::new(id.parse().ok()?)),
        ("sources", id, "icon") => Asset::SourceIcon(SourceId::new(id.parse().ok()?)),
        _ => return None,
    };
    segments.next().is_none().then_some(asset)
}

fn status(code: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = code;
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoded_and_plain_paths_are_read() {
        assert_eq!(
            parse("/clips%2F12%2Fthumbnail"),
            Some(Asset::ClipThumbnail(ClipId::new(12)))
        );
        assert_eq!(
            parse("/clips/3/image"),
            Some(Asset::ClipImage(ClipId::new(3)))
        );
        assert_eq!(
            parse("/sources/7/icon"),
            Some(Asset::SourceIcon(SourceId::new(7)))
        );
    }

    #[test]
    fn unknown_or_malformed_paths_are_rejected() {
        for path in [
            "/",
            "/clips/x/image",
            "/clips/1/video",
            "/clips/1/image/extra",
            "/other/1/icon",
        ] {
            assert_eq!(parse(path), None, "{path}");
        }
    }
}
