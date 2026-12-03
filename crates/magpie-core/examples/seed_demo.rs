//! Fills a history database with a made-up demo history, for screenshots.
//!
//! ```sh
//! cargo run -p magpie-core --example seed_demo -- <manifest.json> <icons-dir> <files-dir> <history.sqlite3>
//! ```
//!
//! The manifest lists the source applications and the clips, oldest first;
//! `tools/media/demo-history.json` is the one the screenshots use. Images are
//! read relative to the manifest. What depends on the machine comes from two
//! directories: `<icons-dir>/<source>.png` for each application that has an
//! icon, and `<files-dir>`, where the files of file clips live. Every clip
//! goes through [`History::record`], exactly as a real copy would.

use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use magpie_core::{
    Capture, ClipboardContent, History, PngImage, RecordOutcome, SourceApp, Timestamp,
};
use serde::Deserialize;

const MILLIS_PER_MINUTE: i64 = 60 * 1000;
const USAGE: &str = "usage: seed_demo <manifest.json> <icons-dir> <files-dir> <history.sqlite3>";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Manifest {
    sources: HashMap<String, DemoSource>,
    clips: Vec<DemoClip>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DemoSource {
    name: String,
    /// The executable path or bundle id the application is known by.
    identity: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DemoClip {
    /// How long ago the clip was copied.
    minutes_ago: u32,
    /// A key of `sources`.
    source: String,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    html: Option<String>,
    /// An image file, relative to the manifest.
    #[serde(default)]
    image: Option<PathBuf>,
    /// File names inside the files directory.
    #[serde(default)]
    files: Vec<String>,
    #[serde(default)]
    pinned: bool,
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(manifest_path), Some(icons), Some(files), Some(database)) = (
        arguments.next(),
        arguments.next(),
        arguments.next(),
        arguments.next(),
    ) else {
        return Err(USAGE.into());
    };
    let manifest: Manifest = serde_json::from_str(&fs::read_to_string(&manifest_path)?)?;
    let manifest_dir = manifest_path.parent().unwrap_or(Path::new("."));

    let mut history = History::open(&database, None)?;
    let now = Timestamp::now();
    let mut recorded = 0;
    for clip in manifest.clips {
        let source = manifest
            .sources
            .get(&clip.source)
            .ok_or_else(|| format!("the manifest has no source named {}", clip.source))?;
        let capture = Capture {
            content: content(&clip, manifest_dir, &files)?,
            source: Some(SourceApp {
                identity: source.identity.clone(),
                name: source.name.clone(),
                icon: icon(&icons, &clip.source)?,
            }),
        };
        let copied_at = Timestamp::from_millis(
            now.as_millis() - i64::from(clip.minutes_ago) * MILLIS_PER_MINUTE,
        );
        match history.record(capture, copied_at)? {
            RecordOutcome::Added(id) | RecordOutcome::Refreshed(id) => {
                if clip.pinned {
                    history.set_pinned(id, true)?;
                }
                recorded += 1;
            }
            RecordOutcome::Skipped(reason) => {
                return Err(format!("a demo clip was not recorded: {reason:?}").into());
            }
        }
    }
    println!("recorded {recorded} clips in {}", database.display());
    Ok(())
}

fn content(
    clip: &DemoClip,
    manifest_dir: &Path,
    files: &Path,
) -> Result<ClipboardContent, Box<dyn Error>> {
    let image = clip
        .image
        .as_ref()
        .map(|path| PngImage::from_encoded(&fs::read(manifest_dir.join(path))?))
        .transpose()?;
    Ok(ClipboardContent {
        text: clip.text.clone(),
        html: clip.html.clone(),
        rtf: None,
        image,
        files: clip.files.iter().map(|name| files.join(name)).collect(),
    })
}

/// The application's icon, when there is one for it.
fn icon(icons: &Path, source: &str) -> Result<Option<PngImage>, Box<dyn Error>> {
    let path = icons.join(format!("{source}.png"));
    if !path.is_file() {
        return Ok(None);
    }
    Ok(Some(PngImage::from_encoded(&fs::read(path)?)?))
}
