use std::fmt;
/// Global result type for hole operations
pub type HoleResult<T> = std::result::Result<T, HoleError>;
/// Global error type for hole operations
#[derive(Debug)]
pub enum HoleError {
    /// I/O error
    Io(std::io::Error),
    /// Invalid message format
    InvalidMessage(String),
    /// Operation timeout
    Timeout,
    /// Hole punching failed
    PunchFailed,
    /// Peer not found
    PeerNotFound,
    /// Connection closed
    ConnectionClosed,
    /// Invalid address
    InvalidAddress(String),
    /// Serialization error
    Serialization(String),
    /// Server error
    Server(String),
}
impl fmt::Display for HoleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(e) => write!(f, "IO error: {}", e),
            Self::InvalidMessage(msg) => write!(f, "Invalid message: {}", msg),
            Self::Timeout => write!(f, "Operation timeout"),
            Self::PunchFailed => write!(f, "Hole punching failed"),
            Self::PeerNotFound => write!(f, "Peer not found"),
            Self::ConnectionClosed => write!(f, "Connection closed"),
            Self::InvalidAddress(addr) => write!(f, "Invalid address: {}", addr),
            Self::Serialization(msg) => write!(f, "Serialization error: {}", msg),
            Self::Server(msg) => write!(f, "Server error: {}", msg),
        }
    }
}
impl std::error::Error for HoleError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}
impl From<std::io::Error> for HoleError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<serde_json::Error> for HoleError {
    fn from(e: serde_json::Error) -> Self {
        Self::Serialization(e.to_string())
    }
}
