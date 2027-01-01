/// Errors of the system integration. The text is shown to the user.
#[derive(Debug, thiserror::Error)]
pub enum WinError {
    #[error("only available on Windows")]
    Unsupported,
    #[error("{what} failed (0x{code:08X})")]
    Api { what: &'static str, code: i32 },
    #[error("{0}")]
    Invalid(String),
    #[error("cancelled")]
    Cancelled,
    /// `ERROR_ACCESS_DENIED`, for example from a window of a program with administrator rights.
    #[error("access denied")]
    Denied,
    #[error("no language for text recognition is installed")]
    NoOcrLanguage,
    #[error(transparent)]
    Core(#[from] noble_core::CoreError),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, WinError>;

#[cfg(windows)]
impl WinError {
    /// Adds the name of the failed call to a Windows error.
    pub fn api(what: &'static str) -> impl FnOnce(windows::core::Error) -> Self {
        move |e| Self::Api { what, code: e.code().0 }
    }
}
