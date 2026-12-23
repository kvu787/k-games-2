// Errors are messages for the person who runs the program. Nothing handles one any other way.

use std::fmt;

use windows_core::HRESULT;

#[derive(Debug)]
pub struct Error(String);

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub fn new(message: impl Into<String>) -> Self {
        Self(message.into())
    }

    // For what the Windows API only reports through GetLastError.
    pub fn last_os_error(operation: &str) -> Self {
        Self(format!(
            "{operation} failed: {}",
            std::io::Error::last_os_error()
        ))
    }

    pub fn hresult(result: HRESULT, operation: &str) -> Self {
        Self(format!(
            "{operation} failed with HRESULT 0x{:08X}",
            result.0
        ))
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

// Says which operation failed.
pub trait Check<T> {
    fn check(self, operation: &str) -> Result<T>;
}

impl<T> Check<T> for windows_core::Result<T> {
    fn check(self, operation: &str) -> Result<T> {
        self.map_err(|error| Error::hresult(error.code(), operation))
    }
}

impl Check<()> for HRESULT {
    fn check(self, operation: &str) -> Result<()> {
        if self.is_err() {
            Err(Error::hresult(self, operation))
        } else {
            Ok(())
        }
    }
}
