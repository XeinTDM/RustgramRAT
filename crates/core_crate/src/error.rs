use thiserror::Error;

#[derive(Error, Debug)]
pub enum RatError {
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("Network error: {0}")]
    NetworkError(String),
    
    #[error("Command execution failed: {0}")]
    CommandFailed(String),
    
    #[error("Registry error: {0}")]
    RegistryError(String),

    #[error("Python execution error: {0}")]
    PythonError(String),

    #[error("Audio error: {0}")]
    AudioError(String),

    #[error("Unauthorized access attempt")]
    Unauthorized,

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, RatError>;
