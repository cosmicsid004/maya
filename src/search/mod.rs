// search/mod.rs

use std::fmt;
use std::time::Duration;

use crate::config::REQUEST_TIMEOUT;

mod duckduckgo;
mod parse;

pub use duckduckgo::DuckDuckGoProvider;

#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SearchError {
    EmptyQuery,
    Timeout(Duration),
    HttpStatus { status: u16 },
    Network(String),
    Parse(String),
}

// looks of error for the user
// Display defines how a value should appear to a user when formatted as text.
impl fmt::Display for SearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyQuery => write!(f, "Please enter a query."),
            Self::Timeout(t) => write!(f, "Timeout after {t:?}"),
            Self::HttpStatus { status: code } => match code {
                400 => write!(f, "Bad Request (400)"),
                401 => write!(f, "Unauthorized (401)"),
                403 => write!(f, "Forbidden (403)"),
                404 => write!(f, "Not Found (404)"),
                429 => write!(f, "Too Many Requests (429)"),
                500..=599 => write!(f, "Server Error ({code})"),
                _ => write!(f, "HTTP Error ({code})"),
            },
            Self::Network(n) => write!(f, "Network error: {n}"),
            Self::Parse(p) => write!(f, "Parse error: {p}"),
        }
    }
}

// conversting request error to SearchError type
impl From<reqwest::Error> for SearchError {
    fn from(value: reqwest::Error) -> Self {
        if value.is_timeout() {
            SearchError::Timeout(REQUEST_TIMEOUT)
        } else if let Some(status) = value.status() {
            SearchError::HttpStatus {
                status: status.as_u16(),
            }
        } else {
            SearchError::Network(value.to_string())
        }
    }
}

// // Implements the standard Error trait for SearchError.
impl std::error::Error for SearchError {}

pub trait SearchProvider {
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, SearchError>;
}

pub struct FakeProvider;

impl SearchProvider for FakeProvider {
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, SearchError> {
        if query.trim().is_empty() {
            return Err(SearchError::EmptyQuery);
        }

        Ok(vec![
            SearchResult {
                title: "Rust".to_string(),
                url: "http://rust.com".to_string(),
                snippet: "something related to rust".to_string(),
            },
            SearchResult {
                title: "python".to_string(),
                url: "http://python.com".to_string(),
                snippet: "something related to python".to_string(),
            },
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_is_rejected() {
        let provider = FakeProvider;

        assert_eq!(provider.search(""), Err(SearchError::EmptyQuery));

        assert_eq!(provider.search("   "), Err(SearchError::EmptyQuery));
    }

    #[test]
    fn rust_query_returns_two_results() {
        let provider = FakeProvider;

        let results = provider.search("rust").unwrap();

        assert_eq!(results.len(), 2);
    }

    #[test]
    fn empty_query_error_message() {
        assert_eq!(SearchError::EmptyQuery.to_string(), "Please enter a query.");
    }

    #[test]
    fn timeout_error_message() {
        let error = SearchError::Timeout(Duration::from_secs(5));

        assert_eq!(error.to_string(), "Timeout after 5s");
    }

    #[test]
    fn http_status_messages() {
        let cases = [
            (404, "Not Found (404)"),
            (503, "Server Error (503)"),
            (418, "HTTP Error (418)"),
            (598, "Server Error (598)"),
            (599, "Server Error (599)"),
            (600, "HTTP Error (600)"),
        ];
        for (status, expected) in cases {
            let err = SearchError::HttpStatus { status };
            assert_eq!(err.to_string(), expected);
        }
    }
}
