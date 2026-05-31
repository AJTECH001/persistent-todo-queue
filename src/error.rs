use std::fmt;
use std::io;

#[derive(Debug)]
pub enum TodoError {
    Io(io::Error),
    Serialization(String),
    SystemTime(String),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::Io(err) => write!(f, "IO error: {}", err),
            TodoError::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            TodoError::SystemTime(msg) => write!(f, "System time error: {}", msg),
        }
    }
}

impl std::error::Error for TodoError {}

impl From<io::Error> for TodoError {
    fn from(err: io::Error) -> Self {
        TodoError::Io(err)
    }
}

impl From<std::time::SystemTimeError> for TodoError {
    fn from(err: std::time::SystemTimeError) -> Self {
        TodoError::SystemTime(err.to_string())
    }
}

pub type TodoResult<T> = Result<T, TodoError>;
