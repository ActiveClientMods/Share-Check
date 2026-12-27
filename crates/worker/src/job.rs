//! Limits what a worker may use.

use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};

use tokio::process::Child;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows::core::{Error, PCWSTR};

/// A job object of Windows. The process in it ends when this is dropped, also when the app crashes.
pub struct Job(OwnedHandle);

impl Job {
    /// Creates a job whose process gets at most `memory` bytes.
    ///
    /// # Errors
    ///
    /// Fails when Windows refuses to create it.
    pub fn new(memory: usize) -> Result<Self, Error> {
        // SAFETY: Nothing is passed, and the new handle belongs to nobody else.
        let job = unsafe {
            let handle = CreateJobObjectW(None, PCWSTR::null())?;
            Self(OwnedHandle::from_raw_handle(handle.0))
        };
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        limits.ProcessMemoryLimit = memory;
        let size = u32::try_from(size_of_val(&limits))?;
        // SAFETY: The pointer and the size belong to `limits`, which lives until the call returns.
        unsafe {
            SetInformationJobObject(
                job.handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size,
            )?;
        }
        Ok(job)
    }

    /// Puts `child` into the job.
    ///
    /// # Errors
    ///
    /// Fails when `child` has already ended.
    pub fn add(&self, child: &Child) -> Result<(), Error> {
        let process = child
            .raw_handle()
            .ok_or_else(|| Error::from(io::Error::from(io::ErrorKind::NotFound)))?;
        // SAFETY: Both handles are open, as `self` and `child` own them.
        unsafe { AssignProcessToJobObject(self.handle(), HANDLE(process)) }
    }

    /// Returns the handle for calls to Windows.
    fn handle(&self) -> HANDLE {
        HANDLE(self.0.as_raw_handle())
    }
}
