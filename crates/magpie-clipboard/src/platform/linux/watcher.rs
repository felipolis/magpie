//! The watcher thread, and the pipe that stops it.
//!
//! Both display-server backends block on their connection's socket. The
//! watcher also polls the read end of a pipe whose write end the backend
//! holds: dropping the backend closes the pipe, which wakes the watcher at
//! once, whatever it is waiting for.

use std::io::{self, PipeReader, PipeWriter, Read};
use std::os::fd::{AsFd, BorrowedFd};
use std::thread::{self, JoinHandle};
use std::time::Instant;

use rustix::event::{PollFd, PollFlags, Timespec, poll};

use crate::{Error, Result};

/// The name of the thread that watches the clipboard.
const THREAD_NAME: &str = "magpie-clipboard";

/// Size of each read from a transfer pipe.
const READ_CHUNK_BYTES: usize = 64 * 1024;

/// A running watcher thread. Dropping it stops the thread and joins it.
#[derive(Debug)]
pub(super) struct WatcherThread {
    stop: Option<PipeWriter>,
    thread: Option<JoinHandle<()>>,
}

impl WatcherThread {
    /// Runs `body` on the watcher thread; it should return soon after its
    /// [`StopSignal`] reports [`Readiness::Stopped`].
    pub(super) fn spawn(body: impl FnOnce(StopSignal) + Send + 'static) -> Result<Self> {
        let (reader, writer) =
            io::pipe().map_err(|error| Error::Watch(format!("no stop pipe: {error}")))?;
        let thread = thread::Builder::new()
            .name(THREAD_NAME.to_owned())
            .spawn(move || body(StopSignal(reader)))
            .map_err(|error| Error::Watch(format!("the watcher thread did not start: {error}")))?;
        Ok(Self {
            stop: Some(writer),
            thread: Some(thread),
        })
    }
}

impl Drop for WatcherThread {
    fn drop(&mut self) {
        // Closing the write end makes the read end readable (end of file).
        drop(self.stop.take());
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            tracing::error!("the clipboard watcher thread panicked");
        }
    }
}

/// What ended a wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Readiness {
    /// The awaited descriptor has data (or reached end of file).
    Readable,
    /// The backend was dropped: the watcher must return.
    Stopped,
    /// The deadline passed first.
    TimedOut,
}

/// The watcher's end of the stop pipe.
#[derive(Debug)]
pub(super) struct StopSignal(PipeReader);

impl StopSignal {
    /// Waits until `fd` is readable, the backend is dropped, or `deadline`
    /// passes (`None` waits without a deadline). A stop wins over data.
    pub(super) fn wait(
        &self,
        fd: BorrowedFd<'_>,
        deadline: Option<Instant>,
    ) -> io::Result<Readiness> {
        let readable = PollFlags::IN | PollFlags::HUP | PollFlags::ERR;
        loop {
            let timeout = match deadline {
                None => None,
                Some(deadline) => {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        return Ok(Readiness::TimedOut);
                    }
                    Some(Timespec::try_from(remaining).map_err(io::Error::other)?)
                }
            };
            let mut fds = [
                PollFd::from_borrowed_fd(self.0.as_fd(), PollFlags::IN),
                PollFd::from_borrowed_fd(fd, PollFlags::IN),
            ];
            match poll(&mut fds, timeout.as_ref()) {
                Ok(0) => return Ok(Readiness::TimedOut),
                Ok(_) if fds[0].revents().intersects(readable) => return Ok(Readiness::Stopped),
                Ok(_) => return Ok(Readiness::Readable),
                Err(rustix::io::Errno::INTR) => {}
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// Reads `source` to its end, giving up when `deadline` passes or the
    /// backend is dropped. Returns `None` in both cases.
    pub(super) fn read_to_end(
        &self,
        mut source: impl Read + AsFd,
        deadline: Instant,
    ) -> io::Result<Option<Vec<u8>>> {
        let mut bytes = Vec::new();
        let mut chunk = vec![0; READ_CHUNK_BYTES];
        loop {
            match self.wait(source.as_fd(), Some(deadline))? {
                Readiness::Readable => {}
                Readiness::Stopped | Readiness::TimedOut => return Ok(None),
            }
            // `poll` reported data or end of file, so this read does not block.
            match source.read(&mut chunk) {
                Ok(0) => return Ok(Some(bytes)),
                Ok(read) => bytes.extend_from_slice(&chunk[..read]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    }
}
