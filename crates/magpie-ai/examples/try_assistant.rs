//! Downloads llama.cpp and Gemma 4 into a folder (checking every checksum),
//! starts the assistant, and has it rewrite, translate and describe. A
//! manual check of the real model; tests cover the logic around it.
//!
//! `cargo run -p magpie-ai --example try_assistant -- <models folder> <image> [light]`

use std::error::Error;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use magpie_ai::Assistant;
use magpie_models::{Feature, ModelStore, catalog};

const TEXT: &str = "oi pessoal, a reuniao de amanha foi adiada pra sexta as 10h, \
alguem consegue avisar o time de design?";

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args().skip(1);
    let (Some(folder), Some(image_path)) = (arguments.next(), arguments.next()) else {
        return Err("usage: try_assistant <models folder> <image> [light]".into());
    };
    let light = arguments.next().is_some_and(|argument| argument == "light");
    let feature = if light {
        Feature::AssistantLight
    } else {
        Feature::Assistant
    };
    let (model, projector) = if light {
        (
            catalog::ASSISTANT_LIGHT_MODEL,
            catalog::ASSISTANT_LIGHT_PROJECTOR,
        )
    } else {
        (catalog::ASSISTANT_MODEL, catalog::ASSISTANT_PROJECTOR)
    };
    let store = ModelStore::new(PathBuf::from(folder));
    let assets = feature
        .assets()
        .ok_or("no llama.cpp build for this computer")?;
    let mut last = u64::MAX;
    store.install(
        &assets,
        &mut |progress| {
            let percent = progress.done * 100 / progress.total.max(1);
            if percent != last && percent % 5 == 0 {
                println!("download {percent}%");
                last = percent;
            }
        },
        &AtomicBool::new(false),
    )?;
    let server = store.path(&catalog::LLAMA_SERVER.ok_or("no llama.cpp build")?);

    let started = Instant::now();
    let assistant = Assistant::start(
        &server,
        &store.path(&model),
        &store.path(&projector),
        true,
        &AtomicBool::new(false),
    )?;
    println!("ready in {:?}", started.elapsed());

    for instruction in [
        "Fix spelling and grammar.",
        "Make it more formal.",
        "Translate to Spanish.",
        "Translate to English.",
    ] {
        let started = Instant::now();
        let answer = assistant.rewrite(instruction, TEXT)?;
        println!("\n{instruction} ({:?})\n{answer}", started.elapsed());
    }
    let started = Instant::now();
    let description = assistant.describe(&std::fs::read(image_path)?)?;
    println!("\ndescription ({:?})\n{description}", started.elapsed());
    Ok(())
}
