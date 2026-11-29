// reader/mod.rs

use std::fmt;
use std::time::Duration;

use crate::config::REQUEST_TIMEOUT;

pub use article::{Article, ArticleUrl, Block};
pub use extract::extract;

mod article;
mod extract;

#[derive(Debug, Clone, PartialEq)]
pub enum ReaderError {
    InvalidUrl(String),
    Network(String),
    HttpStatus { status: u16 },
    Timeout(Duration),
    Extraction(String), // HTML cannot be processed into the expected article structure
}

impl fmt::Display for ReaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUrl(url) => write!(f, "Invalid URL: {url}"),
            Self::Network(net) => write!(f, "Network error: {net}"),
            Self::HttpStatus { status } => write!(f, "HTTP status: {status}"),
            Self::Timeout(time) => write!(f, "Request timeout duration {time:?}"),
            Self::Extraction(exc) => write!(f, "Artical extraction failed: {exc}"),
        }
    }
}

impl std::error::Error for ReaderError {}

impl From<reqwest::Error> for ReaderError {
    fn from(value: reqwest::Error) -> Self {
        if value.is_timeout() {
            Self::Timeout(REQUEST_TIMEOUT)
        } else if let Some(status) = value.status() {
            Self::HttpStatus {
                status: status.as_u16(),
            }
        } else {
            Self::Network(value.to_string())
        }
    }
}
