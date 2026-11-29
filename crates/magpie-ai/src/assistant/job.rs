//! A Windows job object that ends the server when Magpie ends, even when
//! Magpie crashes: closing the job's last handle kills every process in it.
#![allow(
    unsafe_code,
    reason = "job objects are created and assigned through Win32 calls"
)]

use std::os::windows::io::AsRawHandle as _;
use std::process::Child;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
use windows::core::PCWSTR;

use crate::error::{Error, Result};

#[derive(Debug)]
pub(super) struct KillOnClose(HANDLE);

// SAFETY: a job handle is a kernel object handle, usable from any thread.
unsafe impl Send for KillOnClose {}
// SAFETY: once created, the handle is only used by `drop`, which takes
// `&mut self`; sharing `&KillOnClose` between threads gives no access to it.
unsafe impl Sync for KillOnClose {}

impl KillOnClose {
    pub(super) fn new(child: &Child) -> Result<Self> {
        // SAFETY: no security attributes and no name: a private job.
        let job = unsafe { CreateJobObjectW(None, PCWSTR::null()) }
            .map_err(|error| windows_error(&error))?;
        let job = Self(job);
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let size = u32::try_from(size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>())
            .map_err(|error| Error::Assistant(error.to_string()))?;
        // SAFETY: `limits` is the structure this information class expects,
        // and lives until the call returns.
        unsafe {
            SetInformationJobObject(
                job.0,
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size,
            )
        }
        .map_err(|error| windows_error(&error))?;
        // SAFETY: the child's handle is valid while `child` is alive.
        unsafe { AssignProcessToJobObject(job.0, HANDLE(child.as_raw_handle())) }
            .map_err(|error| windows_error(&error))?;
        Ok(job)
    }
}

impl Drop for KillOnClose {
    fn drop(&mut self) {
        // SAFETY: the handle came from `CreateJobObjectW` and is closed once.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn windows_error(error: &windows::core::Error) -> Error {
    Error::Assistant(format!("the server could not be tied to Magpie: {error}"))
}
