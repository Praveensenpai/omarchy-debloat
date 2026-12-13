use std::fmt;
use std::io;

#[derive(Debug)]
pub enum AppError {
    SudoFailed,
    Cancelled,
    Io(io::Error),
    CommandFailed(String),
}

impl AppError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Cancelled => 130,
            Self::SudoFailed | Self::Io(_) | Self::CommandFailed(_) => 1,
        }
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SudoFailed => write!(f, "sudo authentication failed"),
            Self::Cancelled => write!(f, "selection cancelled"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::CommandFailed(msg) => write!(f, "{msg}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
