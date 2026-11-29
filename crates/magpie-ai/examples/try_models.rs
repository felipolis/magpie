//! Downloads the runtime and models into a folder (checking every checksum),
//! then reads the text of an image and ranks a few clips by meaning for
//! queries in English, Portuguese and Spanish. A manual check of the real
//! models; tests cover the logic around them.
//!
//! `cargo run -p magpie-ai --example try_models -- <models folder> <image>`

use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use magpie_ai::{Embedder, ImageReader, Runtime};
use magpie_models::{Feature, ModelStore, catalog};

const CLIPS: [&str; 6] = [
    "Reunião de planejamento na quinta às 15h na sala Kestrel",
    "Factura del alquiler de noviembre: 950 euros",
    "The flight to Lisbon leaves at 7:40 from gate 12",
    "fn main() { println!(\"hello\"); }",
    "Receita de bolo de cenoura com cobertura de chocolate",
    "Password reset link expires in 24 hours",
];
const QUERIES: [&str; 5] = [
    "meeting schedule",
    "conta para pagar",
    "viaje en avión",
    "sobremesa",
    "código rust",
];

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(folder), Some(image_path)) = (arguments.next(), arguments.next()) else {
        return Err("usage: try_models <models folder> <image>".into());
    };
    let store = ModelStore::new(&folder);
    for feature in [Feature::ImageText, Feature::Meaning] {
        let assets = feature.assets().ok_or("no runtime for this computer")?;
        let mut last_percent = u64::MAX;
        store.install(
            &assets,
            &mut |progress| {
                let percent = progress.done * 100 / progress.total.max(1);
                if percent != last_percent && percent % 10 == 0 {
                    println!("{feature:?}: {percent}%");
                    last_percent = percent;
                }
            },
            &AtomicBool::new(false),
        )?;
    }
    let runtime_asset = catalog::RUNTIME.ok_or("no runtime for this computer")?;
    let runtime = Runtime::load(&store.path(&runtime_asset))?;

    let started = Instant::now();
    let mut reader = ImageReader::open(
        &runtime,
        &store.path(&catalog::TEXT_DETECTOR),
        &store.path(&catalog::TEXT_RECOGNIZER),
        &store.path(&catalog::TEXT_DICTIONARY),
    )?;
    let image = std::fs::read(&image_path)?;
    let read = reader.read(&image)?;
    println!(
        "--- text in the image ({:?}, {} lines not read) ---\n{}\n---",
        started.elapsed(),
        read.unread_lines,
        read.text
    );

    let started = Instant::now();
    let mut embedder = Embedder::open(
        &runtime,
        &store.path(&catalog::TEXT_ENCODER),
        &store.path(&catalog::IMAGE_ENCODER),
        &store.path(&catalog::TOKENIZER),
    )?;
    println!("models open in {:?}", started.elapsed());
    let started = Instant::now();
    let documents = CLIPS
        .iter()
        .map(|clip| embedder.document(clip))
        .collect::<Result<Vec<_>, _>>()?;
    println!("{} clips embedded in {:?}", CLIPS.len(), started.elapsed());
    let started = Instant::now();
    let picture = embedder.image(&image)?;
    println!("image embedded in {:?}", started.elapsed());

    for query in QUERIES {
        let vector = embedder.query(query)?;
        let mut ranked: Vec<(f32, &str)> = documents
            .iter()
            .zip(CLIPS)
            .map(|(document, clip)| (dot(&vector, document), clip))
            .collect();
        ranked.sort_by(|first, second| second.0.total_cmp(&first.0));
        println!(
            "\n{query:?}\n  1. {:.3} {}\n  2. {:.3} {}\n  image: {:.3}",
            ranked[0].0,
            ranked[0].1,
            ranked[1].0,
            ranked[1].1,
            dot(&vector, &picture)
        );
    }
    Ok(())
}

fn dot(first: &[f32], second: &[f32]) -> f32 {
    first.iter().zip(second).map(|(a, b)| a * b).sum()
}
