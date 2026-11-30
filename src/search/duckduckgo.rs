// search/duckduckgo.rs

use crate::config::REQUEST_TIMEOUT;
use crate::search::{SearchError, SearchProvider, SearchResult, parse};

pub struct DuckDuckGoProvider {
    // an HTTP client.
    client: reqwest::blocking::Client,
}

impl DuckDuckGoProvider {
    pub fn new() -> Result<Self, SearchError> {
        let client = reqwest::blocking::Client::builder() // start building https client
            .timeout(REQUEST_TIMEOUT)
            .user_agent(crate::config::USER_AGENT)
            .build()?; // creates the client
        Ok(Self { client })
    }

    // we only get the raw HTML page using this function
    fn fetch_html(&self, query: &str) -> Result<String, SearchError> {
        let body = self
            .client
            .get("https://html.duckduckgo.com/html/")
            .query(&[("q", query)])
            .send()?
            .error_for_status()?
            .text()?;

        Ok(body)
    }
}

impl SearchProvider for DuckDuckGoProvider {
    fn search(&self, query: &str) -> Result<Vec<SearchResult>, SearchError> {
        if query.trim().is_empty() {
            return Err(SearchError::EmptyQuery);
        }

        let html = self.fetch_html(query)?;

        parse::parse_results(&html)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_is_rejected_without_network() {
        let provider = DuckDuckGoProvider::new().unwrap();

        assert_eq!(provider.search(""), Err(SearchError::EmptyQuery));

        assert_eq!(provider.search("  "), Err(SearchError::EmptyQuery));
    }

    #[test]
    #[ignore = "Requires internet access"]
    fn fetch_html_returns_body() {
        let provider = DuckDuckGoProvider::new().unwrap();
        let html = provider.fetch_html("rust").unwrap();

        println!("{}", html);

        assert!(!html.is_empty());
    }
}
