use std::time::Duration;

#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SearchError {
    EmptyQuery,
    TimeOut(Duration),
    HttpStatus { status: u16 },
    Network(String),
    Parse(String),
}

pub trait SearchProvider {
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, SearchError>;
}

pub struct FakeProvider;

impl SearchProvider for FakeProvider {
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, SearchError> {
        if query.trim().is_empty() {
            return Err(SearchError::EmptyQuery);
        }

        Ok(vec![SearchResult {
            title: "Rust".to_string(),
            url: "http://rust.com".to_string(),
            snippet: "something related to rust".to_string(),
        },
        SearchResult {
            title: "python".to_string(),
            url: "http://python.com".to_string(),
            snippet: "something related to python".to_string(),
        }
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_returns_error() {
        let provider = FakeProvider;
        let result = provider.search("   ");
        assert_eq!(result, Err(SearchError::EmptyQuery));
    }

    #[test]
    fn normal_query_return_two_results() {
        let provider = FakeProvider;
        let result = provider.search("query").unwrap();
        assert_eq!(result.len(), 2);
    }
}