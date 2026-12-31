//! The assistant: Gemma 4 served by llama.cpp's `llama-server`, run as a
//! child process that only this app can talk to (it listens on localhost
//! and requires a random key). It rewrites texts, describes images,
//! transcribes their text and translates searches.

#[cfg(windows)]
mod job;

use std::fmt::{self, Write as _};
use std::net::TcpListener;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD as BASE64;
use serde_json::{Value, json};

use crate::error::{Error, Result};

const HOST: &str = "127.0.0.1";
/// Tokens of context, shared by the requests running at once: room for a
/// long clip and its rewrite, and a short search beside it.
const CONTEXT_TOKENS: &str = "9216";
/// Requests answered at once, so a search is never stuck behind the
/// description of an image.
const PARALLEL_REQUESTS: &str = "2";
/// Clips longer than this are too long to rewrite in one go.
pub const MAX_TEXT_CHARS: usize = 12_000;
/// Tokens an image may take; enough to describe it, Gemma 4 allows up to 1120.
const IMAGE_TOKENS: &str = "280";
/// Loading a model of several gigabytes from disk can take a while.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(300);
const HEALTH_POLL: Duration = Duration::from_millis(250);
/// One answer, even a long rewrite on a slow computer, ends within this.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(300);
/// A search goes on without its translation rather than wait longer: a
/// translation takes a fraction of a second unless the server is busy.
const SEARCH_TIMEOUT: Duration = Duration::from_secs(8);
/// Bytes of the random key that guards the server.
const KEY_BYTES: usize = 32;
/// Lower than the model card's 1.0: rewrites should stay close to the text.
const TEMPERATURE: f64 = 0.3;
const TOP_P: f64 = 0.95;
const TOP_K: u32 = 64;
/// Room for a description of one or two sentences.
const DESCRIPTION_TOKENS: u32 = 128;
/// Room for a search, translated.
const SEARCH_TOKENS: u32 = 32;
/// Room for the text of a strip of a few lines.
const TRANSCRIPT_TOKENS: u32 = 300;
/// A rewrite may be longer than its text, but not without bound.
const MIN_REWRITE_TOKENS: usize = 256;
/// A "translation" this many times longer than the search (plus a little)
/// is an answer to it, not a translation.
const MAX_TRANSLATION_GROWTH: usize = 3;
const TRANSLATION_SLACK_CHARS: usize = 20;
/// Labels a model may put before a translation despite being told not to.
const TRANSLATION_LABELS: [&str; 4] = ["english:", "translation:", "translated:", "query:"];

const REWRITE_SYSTEM: &str = "You rewrite the user's text exactly as the instruction says. \
Reply with the rewritten text only: no introduction, quotes, notes or explanations. \
Keep the text's language unless the instruction asks for a translation, and keep its \
formatting, names, numbers and links.";
/// In English: a search in another language is translated to English too.
const DESCRIBE_PROMPT: &str = "Describe this image in English, in one or two short \
sentences, for finding it later by searching: say what it shows and the most important \
visible text. Reply with the description only.";
/// For text in a script the image text reader does not know.
const TRANSCRIBE_PROMPT: &str = "Transcribe all the text in this image exactly as written, \
line by line, in its original language and script. Reply with the text only.";
const TRANSLATE_SYSTEM: &str = "Translate the search query to English. Assume it is in another \
language unless it is plainly an English phrase, a name, a code or a number; keep those \
unchanged. Reply with the English query only.";
/// Searches translated before the user's, as if in the same conversation:
/// short words often exist in several languages ("main" is French for
/// "hand"), and examples keep the model from taking them for English better
/// than being told to. With them Gemma 4 E4B translated 191 of 194 test
/// searches in six languages, against 182; E2B did as well with as without.
const TRANSLATION_EXAMPLES: [(&str, &str); 10] = [
    ("cadeira", "chair"),
    ("main", "hand"),
    ("Kind am Fenster", "child at the window"),
    ("窓", "window"),
    ("сапоги", "boots"),
    ("Maria Souza", "Maria Souza"),
    ("docker compose", "docker compose"),
    ("mesa de madera", "wooden table"),
    ("Regal", "shelf"),
    ("lune", "moon"),
];

/// The key that guards the server, kept out of logs.
struct Key(String);

impl fmt::Debug for Key {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Key(hidden)")
    }
}

/// What the server answered.
struct Answer {
    text: String,
    /// Whether it ended by itself, rather than at the token limit.
    complete: bool,
}

/// The running server, stopped by [`Assistant::stop`] or when dropped.
#[derive(Debug)]
pub struct Assistant {
    /// Behind a lock so the server can be stopped, or checked on, through a
    /// shared reference.
    child: Mutex<Child>,
    /// Keeps the server tied to this process on Windows, even if it crashes.
    #[cfg(windows)]
    _job: job::KillOnClose,
    base_url: String,
    key: Key,
    client: reqwest::blocking::Client,
}

impl Assistant {
    /// Starts `llama-server` with a model and its vision projector, and
    /// waits until the model is loaded; `cancel` stops the wait, and the
    /// server with it. With `use_gpu`, the server runs the model on the
    /// graphics card it picks (a dedicated one first), if there is any.
    ///
    /// # Errors
    /// Fails when the server cannot start, exits, is not ready in time, or
    /// the start is cancelled.
    pub fn start(
        server: &Path,
        model: &Path,
        projector: &Path,
        use_gpu: bool,
        cancel: &AtomicBool,
    ) -> Result<Self> {
        // reqwest panics without a crypto provider when another crate turned
        // its TLS on; the first provider installed in the process wins.
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::blocking::Client::builder()
            .timeout(ANSWER_TIMEOUT)
            .build()?;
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
            .args([
                "--ctx-size",
                CONTEXT_TOKENS,
                "--parallel",
                PARALLEL_REQUESTS,
            ])
            // One pool of context for every request, not a slice each.
            .arg("--kv-unified")
            .args(["--threads", &threads])
            .args(["--image-max-tokens", IMAGE_TOKENS])
            // Gemma 4 thinks before answering by default: slow, and not needed.
            .args(["--reasoning", "off"])
            .args(["--cache-ram", "0", "--no-ui"])
            .args(if use_gpu {
                &[][..]
            } else {
                &["--device", "none"][..]
            })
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
        let child = command.spawn()?;
        // Dropping a child does not end it: a failure from here on must.
        #[cfg(windows)]
        let (child, job) = match job::KillOnClose::new(&child) {
            Ok(job) => (child, job),
            Err(error) => {
                let mut child = child;
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        };
        let assistant = Self {
            child: Mutex::new(child),
            #[cfg(windows)]
            _job: job,
            base_url: format!("http://{HOST}:{port}"),
            key: Key(key),
            client,
        };
        assistant.wait_until_ready(cancel)?;
        Ok(assistant)
    }

    fn wait_until_ready(&self, cancel: &AtomicBool) -> Result<()> {
        let started = Instant::now();
        while started.elapsed() < STARTUP_TIMEOUT {
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Assistant("the start was cancelled".to_owned()));
            }
            if !self.is_running() {
                return Err(Error::Assistant("the server stopped".to_owned()));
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

    /// Whether the server is still running; it may have crashed.
    #[must_use]
    pub fn is_running(&self) -> bool {
        self.child
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .try_wait()
            .is_ok_and(|status| status.is_none())
    }

    /// Ends the server, even while other requests hold this assistant: the
    /// requests in flight fail.
    pub fn stop(&self) {
        let mut child = self.child.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = child.kill();
        let _ = child.wait();
    }

    /// Rewrites a text as the instruction says, e.g. "Translate to Spanish".
    ///
    /// # Errors
    /// Fails when the text is too long, the rewrite would not fit, or the
    /// server fails.
    pub fn rewrite(&self, instruction: &str, text: &str) -> Result<String> {
        let length = text.chars().count();
        if length > MAX_TEXT_CHARS {
            return Err(Error::Assistant(format!(
                "the text is too long to rewrite ({length} characters, at most {MAX_TEXT_CHARS})"
            )));
        }
        // About two characters per token, with room to grow.
        let max_tokens = (length / 2 + MIN_REWRITE_TOKENS).min(MAX_TEXT_CHARS / 2);
        let answer = self.chat(
            &json!([
                { "role": "system", "content": REWRITE_SYSTEM },
                { "role": "user", "content": format!("{instruction}\n\nText:\n{text}") },
            ]),
            max_tokens,
            TEMPERATURE,
            ANSWER_TIMEOUT,
        )?;
        // Half a rewrite is worse than none: it would be pasted as if whole.
        if !answer.complete {
            return Err(Error::Assistant(
                "the text is too long to rewrite in one go".to_owned(),
            ));
        }
        Ok(clean(&answer.text, Some(text)))
    }

    /// A search query in English: translated, or as it was when it already
    /// is English, a name or a number.
    ///
    /// # Errors
    /// Fails when the server fails or is too busy to answer in time.
    pub fn translate_search(&self, query: &str) -> Result<String> {
        let mut messages = vec![json!({ "role": "system", "content": TRANSLATE_SYSTEM })];
        for (search, english) in TRANSLATION_EXAMPLES {
            messages.push(json!({ "role": "user", "content": search }));
            messages.push(json!({ "role": "assistant", "content": english }));
        }
        messages.push(json!({ "role": "user", "content": query }));
        let answer = self.chat(
            &Value::Array(messages),
            SEARCH_TOKENS as usize,
            // The most likely translation, the same every time.
            0.0,
            SEARCH_TIMEOUT,
        )?;
        Ok(english_query(&answer.text, query))
    }

    /// A short description of an encoded image, for search.
    ///
    /// # Errors
    /// Fails when the server fails.
    pub fn describe(&self, png: &[u8]) -> Result<String> {
        self.look(png, DESCRIBE_PROMPT, DESCRIPTION_TOKENS, TEMPERATURE)
    }

    /// The text of an encoded image, in any script, as written. Best given
    /// a strip of a few lines, which the model sees at full size.
    ///
    /// # Errors
    /// Fails when the server fails.
    pub fn transcribe(&self, png: &[u8]) -> Result<String> {
        // Exactly what is written, the same every time.
        self.look(png, TRANSCRIBE_PROMPT, TRANSCRIPT_TOKENS, 0.0)
    }

    /// Asks about an image. An answer cut at the token limit is kept: most
    /// of a description or a transcript still helps search.
    fn look(&self, png: &[u8], prompt: &str, max_tokens: u32, temperature: f64) -> Result<String> {
        let png = crate::pixels::opaque_png(png)?;
        let image = format!("data:image/png;base64,{}", BASE64.encode(&png));
        // Gemma 4 reads the image before the text.
        let answer = self.chat(
            &json!([{
                "role": "user",
                "content": [
                    { "type": "image_url", "image_url": { "url": image } },
                    { "type": "text", "text": prompt },
                ],
            }]),
            max_tokens as usize,
            temperature,
            ANSWER_TIMEOUT,
        )?;
        Ok(clean(&answer.text, None))
    }

    fn chat(
        &self,
        messages: &Value,
        max_tokens: usize,
        temperature: f64,
        timeout: Duration,
    ) -> Result<Answer> {
        let body = json!({
            "messages": messages,
            "stream": false,
            "temperature": temperature,
            "top_p": TOP_P,
            "top_k": TOP_K,
            "max_tokens": max_tokens,
        });
        let response = self
            .client
            .post(format!("{}/v1/chat/completions", self.base_url))
            .bearer_auth(&self.key.0)
            .header("Content-Type", "application/json")
            .timeout(timeout)
            .body(body.to_string())
            .send()?;
        let status = response.status();
        let body = response.text()?;
        if !status.is_success() {
            let details = serde_json::from_str::<Value>(&body)
                .ok()
                .and_then(|answer| answer["error"]["message"].as_str().map(str::to_owned))
                .unwrap_or_else(|| body.chars().take(200).collect());
            return Err(Error::Assistant(format!(
                "the server answered {status}: {details}"
            )));
        }
        let answer: Value = serde_json::from_str(&body)
            .map_err(|error| Error::Assistant(format!("unreadable answer: {error}")))?;
        let choice = &answer["choices"][0];
        let text = choice["message"]["content"]
            .as_str()
            .ok_or_else(|| Error::Assistant("the answer has no text".to_owned()))?;
        Ok(Answer {
            text: text.to_owned(),
            complete: choice["finish_reason"].as_str() != Some("length"),
        })
    }
}

impl Drop for Assistant {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The answer without the blank lines around it, keeping the indentation of
/// its first line, and without the quotes models sometimes wrap it in,
/// unless the text it came from was quoted itself.
fn clean(answer: &str, source: Option<&str>) -> String {
    let first = answer
        .find(|character: char| !character.is_whitespace())
        .unwrap_or(answer.len());
    let line_start = answer[..first].rfind('\n').map_or(0, |index| index + 1);
    let trimmed = answer[line_start..].trim_end();
    let quoted_source = source.is_some_and(|source| {
        let source = source.trim();
        source.len() > 1 && source.starts_with('"') && source.ends_with('"')
    });
    if quoted_source {
        return trimmed.to_owned();
    }
    trimmed
        .trim_start()
        .strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .filter(|inner| !inner.contains('"'))
        .map_or_else(|| trimmed.to_owned(), |inner| inner.trim().to_owned())
}

/// A translated search, cleaned of what a model may add around it: a label,
/// quotes, a closing period. An answer that is clearly not a translation
/// (much longer than the search) gives the search back as it was.
fn english_query(answer: &str, query: &str) -> String {
    let mut english = answer
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("");
    if !query.contains(':')
        && let Some(label) = TRANSLATION_LABELS.iter().find(|label| {
            english
                .get(..label.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(label))
        })
    {
        english = english[label.len()..].trim_start();
    }
    let english = english
        .trim_matches(|character| matches!(character, '"' | '\'' | '`' | '“' | '”' | '«' | '»'))
        .trim();
    let query = query.trim();
    let ending = |text: &str| {
        text.chars()
            .last()
            .filter(|last| matches!(last, '.' | '!' | '?'))
    };
    let english = match ending(english) {
        Some(_) if ending(query).is_none() => english[..english.len() - 1].trim_end(),
        _ => english,
    };
    let too_long = english.chars().count()
        > query.chars().count() * MAX_TRANSLATION_GROWTH + TRANSLATION_SLACK_CHARS;
    if english.is_empty() || too_long {
        return query.to_owned();
    }
    english.to_owned()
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
        assert_eq!(clean("\n\"Olá, mundo!\"\n", None), "Olá, mundo!");
        assert_eq!(clean("He said \"hi\" twice", None), "He said \"hi\" twice");
        assert_eq!(clean("\"one\" and \"two\"", None), "\"one\" and \"two\"");
    }

    #[test]
    fn answers_keep_the_indentation_of_their_first_line() {
        assert_eq!(
            clean("\n    if ready:\n        go()\n\n", None),
            "    if ready:\n        go()"
        );
    }

    #[test]
    fn a_quoted_text_keeps_its_quotes() {
        let source = "\"To be or not to be\"";
        assert_eq!(
            clean("\"To be, or not to be\"", Some(source)),
            "\"To be, or not to be\""
        );
    }

    #[test]
    fn translations_lose_labels_quotes_and_a_closing_period() {
        assert_eq!(english_query("English: train", "trem"), "train");
        assert_eq!(
            english_query("\"meeting with client.\"", "reunião com cliente"),
            "meeting with client"
        );
        assert_eq!(english_query("Ship\n(Portuguese: navio)", "navio"), "Ship");
        assert_eq!(english_query("Is it done?", "está pronto?"), "Is it done?");
    }

    #[test]
    fn a_search_with_a_colon_keeps_what_looks_like_a_label() {
        assert_eq!(
            english_query("query: users", "query: usuários"),
            "query: users"
        );
    }

    #[test]
    fn an_answer_instead_of_a_translation_gives_the_search_back() {
        let answer = "The capital of France is Paris, a city known for the Eiffel Tower.";
        assert_eq!(english_query(answer, "capital?"), "capital?");
        assert_eq!(english_query("", "navio"), "navio");
    }

    #[test]
    fn keys_are_long_unpredictable_and_kept_out_of_logs() {
        let first = random_key().unwrap();
        assert_eq!(first.len(), KEY_BYTES * 2);
        assert_ne!(first, random_key().unwrap());
        assert_eq!(format!("{:?}", Key(first)), "Key(hidden)");
    }
}
