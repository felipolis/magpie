//! The assistant: Gemma 4 served by llama.cpp's `llama-server`, run as a
//! child process that only this app can talk to (it listens on localhost
//! and requires a random key). It rewrites texts and describes images.

#[cfg(windows)]
mod job;

use std::fmt::Write as _;
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Value, json};

use crate::error::{Error, Result};

const HOST: &str = "127.0.0.1";
/// Tokens of context: room for a long clip and its rewrite.
const CONTEXT_TOKENS: &str = "8192";
/// Clips longer than this are too long to rewrite in one go.
pub const MAX_TEXT_CHARS: usize = 12_000;
/// Tokens an image may take; enough to describe it, Gemma 4 allows up to 1120.
const IMAGE_TOKENS: &str = "280";
/// Loading a model of several gigabytes from disk can take a while.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(300);
const HEALTH_POLL: Duration = Duration::from_millis(250);
/// One answer, even a long rewrite on a slow computer, ends within this.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(300);
/// Bytes of the random key that guards the server.
const KEY_BYTES: usize = 32;
/// Lower than the model card's 1.0: rewrites should stay close to the text.
const TEMPERATURE: f64 = 0.3;
const TOP_P: f64 = 0.95;
const TOP_K: u32 = 64;
/// Room for the description in three languages.
const DESCRIPTION_TOKENS: u32 = 300;
/// A rewrite may be longer than its text, but not without bound.
const MIN_REWRITE_TOKENS: usize = 256;

const REWRITE_SYSTEM: &str = "You rewrite the user's text exactly as the instruction says. \
Reply with the rewritten text only: no introduction, quotes, notes or explanations. \
Keep the text's language unless the instruction asks for a translation, and keep its \
formatting, names, numbers and links.";
/// Searching finds an image by the words of its description, so it is
/// written in each language Magpie supports; the first line is shown.
const DESCRIBE_PROMPT: &str = "Describe this image in one or two short sentences, for \
finding it later by searching: say what it shows and the most important visible text. \
Write the description three times, each on its own line and without labels: first in \
English, then in Brazilian Portuguese, then in Spanish. Reply with those three lines only.";

/// The running server, stopped when dropped.
#[derive(Debug)]
pub struct Assistant {
    child: Child,
    /// Keeps the server tied to this process on Windows, even if it crashes.
    #[cfg(windows)]
    _job: job::KillOnClose,
    base_url: String,
    key: String,
    client: reqwest::blocking::Client,
}

impl Assistant {
    /// Starts `llama-server` with a model and its vision projector, and
    /// waits until the model is loaded.
    ///
    /// # Errors
    /// Fails when the server cannot start, exits, or is not ready in time.
    pub fn start(server: &Path, model: &Path, projector: &Path) -> Result<Self> {
        let port = TcpListener::bind((HOST, 0))?.local_addr()?.port();
        let key = random_key()?;
        let threads = thread::available_parallelism()
            .map_or(2, |count| (count.get() / 2).max(2))
            .to_string();
        let mut command = Command::new(server);
        command
            .arg("--model")
            .arg(model)
            .arg("--mmproj")
            .arg(projector)
            .args(["--host", HOST, "--port", &port.to_string()])
            .args(["--ctx-size", CONTEXT_TOKENS, "--parallel", "1"])
            .args(["--threads", &threads])
            .args(["--image-max-tokens", IMAGE_TOKENS])
            // Gemma 4 thinks before answering by default: slow, and not needed.
            .args(["--reasoning", "off"])
            .args(["--cache-ram", "0", "--no-ui"])
            // The key goes through the environment, which other processes
            // cannot read the way they read a command line.
            .env("LLAMA_API_KEY", &key)
            .current_dir(server.parent().unwrap_or(Path::new(".")))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt as _;
            /// No console window for the server.
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        // reqwest panics without a crypto provider when another crate turned
        // its TLS on; the first provider installed in the process wins.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let child = command.spawn()?;
        #[cfg(windows)]
        let job = job::KillOnClose::new(&child)?;
        let mut assistant = Self {
            child,
            #[cfg(windows)]
            _job: job,
            base_url: format!("http://{HOST}:{port}"),
            key,
            client: reqwest::blocking::Client::builder()
                .timeout(ANSWER_TIMEOUT)
                .build()?,
        };
        assistant.wait_until_ready()?;
        Ok(assistant)
    }

    fn wait_until_ready(&mut self) -> Result<()> {
        let started = Instant::now();
        while started.elapsed() < STARTUP_TIMEOUT {
            if let Some(status) = self.child.try_wait()? {
                return Err(Error::Assistant(format!("the server stopped ({status})")));
            }
            let ready = self
                .client
                .get(format!("{}/health", self.base_url))
                .send()
                .is_ok_and(|response| response.status().is_success());
            if ready {
                return Ok(());
            }
            thread::sleep(HEALTH_POLL);
        }
        Err(Error::Assistant(
            "the model took too long to load".to_owned(),
        ))
    }

    /// Rewrites a text as the instruction says, e.g. "Translate to Spanish".
    ///
    /// # Errors
    /// Fails when the text is too long or the server fails.
    pub fn rewrite(&self, instruction: &str, text: &str) -> Result<String> {
        let length = text.chars().count();
        if length > MAX_TEXT_CHARS {
            return Err(Error::Assistant(format!(
                "the text is too long to rewrite ({length} characters, at most {MAX_TEXT_CHARS})"
            )));
        }
        // About two characters per token, with room to grow.
        let max_tokens = (length / 2 + MIN_REWRITE_TOKENS).min(MAX_TEXT_CHARS / 2);
        self.chat(
            &json!([
                { "role": "system", "content": REWRITE_SYSTEM },
                { "role": "user", "content": format!("{instruction}\n\nText:\n{text}") },
            ]),
            max_tokens,
        )
    }

    /// A short description of an encoded image, for search.
    ///
    /// # Errors
    /// Fails when the server fails.
    pub fn describe(&self, png: &[u8]) -> Result<String> {
        let image = format!("data:image/png;base64,{}", BASE64.encode(png));
        // Gemma 4 reads the image before the text.
        self.chat(
            &json!([{
                "role": "user",
                "content": [
                    { "type": "image_url", "image_url": { "url": image } },
                    { "type": "text", "text": DESCRIBE_PROMPT },
                ],
            }]),
            DESCRIPTION_TOKENS as usize,
        )
    }

    fn chat(&self, messages: &Value, max_tokens: usize) -> Result<String> {
        let body = json!({
            "messages": messages,
            "stream": false,
            "temperature": TEMPERATURE,
            "top_p": TOP_P,
            "top_k": TOP_K,
            "max_tokens": max_tokens,
        });
        let response = self
            .client
            .post(format!("{}/v1/chat/completions", self.base_url))
            .bearer_auth(&self.key)
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .send()?;
        let status = response.status();
        let answer: Value = serde_json::from_str(&response.text()?)
            .map_err(|error| Error::Assistant(format!("unreadable answer: {error}")))?;
        if !status.is_success() {
            let message = answer["error"]["message"].as_str().unwrap_or("no details");
            return Err(Error::Assistant(format!(
                "the server answered {status}: {message}"
            )));
        }
        answer["choices"][0]["message"]["content"]
            .as_str()
            .map(clean)
            .ok_or_else(|| Error::Assistant("the answer has no text".to_owned()))
    }
}

impl Drop for Assistant {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// The answer without the blank lines or quotes models sometimes add.
fn clean(answer: &str) -> String {
    let trimmed = answer.trim();
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .filter(|inner| !inner.contains('"'))
        .unwrap_or(trimmed);
    unquoted.trim().to_owned()
}

fn random_key() -> Result<String> {
    let mut bytes = [0; KEY_BYTES];
    getrandom::fill(&mut bytes).map_err(|error| Error::Assistant(error.to_string()))?;
    Ok(bytes
        .iter()
        .fold(String::with_capacity(KEY_BYTES * 2), |mut key, byte| {
            let _ = write!(key, "{byte:02x}");
            key
        }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_lose_wrapping_quotes_and_blank_lines() {
        assert_eq!(clean("\n\"Olá, mundo!\"\n"), "Olá, mundo!");
        assert_eq!(clean("He said \"hi\" twice"), "He said \"hi\" twice");
        assert_eq!(clean("\"one\" and \"two\""), "\"one\" and \"two\"");
    }

    #[test]
    fn keys_are_long_and_unpredictable() {
        let first = random_key().unwrap();
        assert_eq!(first.len(), KEY_BYTES * 2);
        assert_ne!(first, random_key().unwrap());
    }
}
