//! How much memory the computer has, to pick the assistant model it can run
//! comfortably. The larger model uses about 6 GB while it is on.

use crate::catalog::Feature;

/// Computers with at least this much memory get the larger assistant model.
/// A 16 GB computer reports a little less, as the system keeps some for itself.
const LARGE_ASSISTANT_MEMORY: u64 = 15 * 1024 * 1024 * 1024;

/// The features that make up local AI on this computer: reading images,
/// search by meaning, and the assistant model that suits its memory.
#[must_use]
pub fn local_ai_features() -> [Feature; 3] {
    [
        Feature::ImageText,
        Feature::Meaning,
        assistant_for(total_memory()),
    ]
}

/// The assistant model for a computer with this much memory, the smaller one
/// when it is unknown.
fn assistant_for(memory: Option<u64>) -> Feature {
    match memory {
        Some(bytes) if bytes >= LARGE_ASSISTANT_MEMORY => Feature::Assistant,
        _ => Feature::AssistantLight,
    }
}

/// The installed memory, in bytes, when the system says.
#[cfg(windows)]
#[allow(unsafe_code, reason = "the memory size comes from a Win32 call")]
fn total_memory() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

    let mut status = MEMORYSTATUSEX {
        dwLength: u32::try_from(size_of::<MEMORYSTATUSEX>()).ok()?,
        ..MEMORYSTATUSEX::default()
    };
    // SAFETY: `status` is a writable MEMORYSTATUSEX with its length set, as
    // the call requires.
    unsafe { GlobalMemoryStatusEx(&raw mut status) }.ok()?;
    Some(status.ullTotalPhys)
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code, reason = "the memory size comes from sysctl")]
fn total_memory() -> Option<u64> {
    let mut bytes: u64 = 0;
    let mut size = size_of::<u64>();
    // SAFETY: the name is a valid C string, and `bytes` with `size` describe
    // a writable u64, which is what hw.memsize holds.
    let status = unsafe {
        libc::sysctlbyname(
            c"hw.memsize".as_ptr(),
            (&raw mut bytes).cast(),
            &raw mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    (status == 0).then_some(bytes)
}

#[cfg(target_os = "linux")]
fn total_memory() -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kilobytes: u64 = info
        .lines()
        .find_map(|line| line.strip_prefix("MemTotal:"))?
        .trim()
        .trim_end_matches("kB")
        .trim()
        .parse()
        .ok()?;
    kilobytes.checked_mul(1024)
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
fn total_memory() -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIGABYTE: u64 = 1024 * 1024 * 1024;

    #[test]
    fn computers_with_plenty_of_memory_get_the_larger_model() {
        assert_eq!(assistant_for(Some(32 * GIGABYTE)), Feature::Assistant);
        assert_eq!(
            assistant_for(Some(16 * GIGABYTE - GIGABYTE / 4)),
            Feature::Assistant
        );
    }

    #[test]
    fn others_get_the_smaller_model() {
        assert_eq!(assistant_for(Some(8 * GIGABYTE)), Feature::AssistantLight);
        assert_eq!(assistant_for(None), Feature::AssistantLight);
    }

    #[test]
    fn this_computer_reports_its_memory() {
        assert!(total_memory().is_some_and(|bytes| bytes > GIGABYTE));
    }
}
