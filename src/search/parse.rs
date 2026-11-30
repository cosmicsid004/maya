// search/parse.rs

use scraper::{Html, Selector};
use url::Url;

use crate::search::{SearchError, SearchResult};

// some input: //duckduckgo.com/l/?uddg=https%3A%2F%2Frust%2Dlang.org%2F&rut=abc
pub fn decode_ddg_link(href: &str) -> Option<String> {
    let href = if href.starts_with("//") {
        format!("https:{href}")
    } else {
        href.to_string()
    };

    let url = Url::parse(&href).ok()?;

    if let Some((_, value)) = url.query_pairs().find(|(key, _)| key == "uddg") {
        return Some(value.into_owned());
    }

    if matches!(url.scheme(), "http" | "https") {
        let host = url.host_str()?;
        let is_ddg = host == "duckduckgo.com" || host.ends_with(".duckduckgo.com");
        if !is_ddg {
            return Some(url.to_string());
        }
    }

    None
}

pub(super) fn parse_results(html: &str) -> Result<Vec<SearchResult>, SearchError> {
    let doc = Html::parse_document(html);

    fn parse_selector(selector: &str) -> Result<Selector, SearchError> {
        Selector::parse(selector).map_err(|e| SearchError::Parse(e.to_string()))
    }

    // creating selectors
    let result_selector = parse_selector("div.result")?;
    let title_selector = parse_selector("a.result__a")?;
    let snippet_selector = parse_selector(".result__snippet")?;

    let results: Vec<SearchResult> = doc
        .select(&result_selector)
        .filter_map(|item| {
            // skip sponcered hypothesis
            if item.value().classes().any(|c| c == "result--ad") {
                return None;
            }

            let anchor = item.select(&title_selector).next()?;

            let title = anchor.text().collect::<String>().trim().to_string();

            let href = anchor.value().attr("href")?;
            let url = decode_ddg_link(href)?;

            // missing snippet is allowed
            let snippet = item
                .select(&snippet_selector)
                .next()
                .map(|element| element.text().collect::<String>().trim().to_string())
                .unwrap_or_default();

            Some(SearchResult {
                title,
                url,
                snippet,
            })
        })
        .collect();

    if !results.is_empty() {
        return Ok(results);
    }

    let no_result_selector = parse_selector(".no-results")?;

    if doc.select(&no_result_selector).next().is_some() {
        return Ok(vec![]);
    }

    Err(SearchError::Parse("Unexpected page layout".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_HTML: &str = r#"
        <div class="result">
            <h2>
                <a class="result__a"
                   href="//duckduckgo.com/l/?uddg=https%3A%2F%2Frust-lang.org%2F&rut=abc">
                    Rust Programming Language
                </a>
            </h2>
            <a class="result__snippet">A language empowering everyone.</a>
        </div>
        <div class="result">
            <h2>
                <a class="result__a"
                   href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fdoc.rust-lang.org%2F&rut=def">
                    Rust Documentation
                </a>
            </h2>
            <a class="result__snippet">Official Rust documentation.</a>
        </div>
    "#;

    #[test]
    fn decodes_duckduckgo_redirect() {
        let href = "//duckduckgo.com/l/?uddg=https%3A%2F%2Frust%2Dlang.org%2F&rut=abc";

        assert_eq!(
            decode_ddg_link(href),
            Some("https://rust-lang.org/".to_string())
        );
    }

    #[test]
    fn returns_none_without_uddg() {
        let href = "//duckduckgo.com/l/?rut=abc";

        assert_eq!(decode_ddg_link(href), None);
    }

    #[test]
    fn garbage_html_returns_parse_error() {
        assert_eq!(
            parse_results("<html></html>"),
            Err(SearchError::Parse("Unexpected page layout".into()))
        );
    }

    #[test]
    fn recognized_empty_page_returns_empty_results() {
        let html = r#"<div class="no-results"></div>"#;

        assert_eq!(parse_results(html), Ok(vec![]));
    }

    #[test]
    fn parses_two_results() {
        let results = parse_results(SAMPLE_HTML).unwrap();

        assert_eq!(
            results,
            vec![
                SearchResult {
                    title: "Rust Programming Language".to_string(),
                    url: "https://rust-lang.org/".to_string(),
                    snippet: "A language empowering everyone.".to_string(),
                },
                SearchResult {
                    title: "Rust Documentation".to_string(),
                    url: "https://doc.rust-lang.org/".to_string(),
                    snippet: "Official Rust documentation.".to_string(),
                },
            ]
        );
    }

    const REAL_PAGE: &str = include_str!("../../tests/fixtures/index.html");

    #[test]
    fn parses_real_duckduckgo_page() {
        let results = parse_results(REAL_PAGE).unwrap();

        assert_eq!(results.len(), 10);
        assert_eq!(results[0].url, "https://rust-lang.org/");
        assert!(
            results[0].snippet.starts_with("Rust in production"),
            "Unexpected first snippet: {:?}",
            results[0].snippet
        );
        assert!(
            results[1].snippet.contains("island's"),
            "HTML entity was not decoded: {:?}",
            results[1].snippet
        );
    }

    #[test]
    fn accepts_direct_http_and_https_links() {
        assert_eq!(
            decode_ddg_link("https://rust-lang.org/"),
            Some("https://rust-lang.org/".to_string())
        );
        assert_eq!(
            decode_ddg_link("http://example.com/page"),
            Some("http://example.com/page".to_string())
        );
    }

    #[test]
    fn decode_ddg_link_host_boundaries() {
        assert_eq!(
            decode_ddg_link("https://notduckduckgo.com/"),
            Some("https://notduckduckgo.com/".to_string())
        );
        assert_eq!(decode_ddg_link("https://duckduckgo.com/y.js?ad=1"), None);
        assert_eq!(decode_ddg_link("https://sub.duckduckgo.com/x"), None);
    }

    #[test]
    fn excludes_ad_results_documents_assumption() {
        // Documents an assumption: DuckDuckGo ads are marked with class `result--ad`.
        let html = r#"
            <div class="result result--ad">
                <a class="result__a" href="https://ad.example.com">Sponsored Ad</a>
                <a class="result__snippet">Ad snippet</a>
            </div>
            <div class="result">
                <a class="result__a" href="https://example.org">Organic Result</a>
                <a class="result__snippet">Organic snippet</a>
            </div>
        "#;

        let results = parse_results(html).unwrap();

        assert_eq!(
            results,
            vec![SearchResult {
                title: "Organic Result".to_string(),
                url: "https://example.org/".to_string(),
                snippet: "Organic snippet".to_string(),
            }]
        );
    }
    
    #[test]
    fn parses_direct_links_page() {
        let html = include_str!("../../tests/fixtures/ddg_direct_links.html");
        let results = parse_results(html).expect("expected valid search results");

        assert_eq!(results.len(), 10);
        for result in &results {
            assert!(
                result.url.starts_with("http://") || result.url.starts_with("https://"),
                "expected absolute http(s) URL, got: {}",
                result.url
            );
            assert!(
                !result.url.contains("duckduckgo.com"),
                "unexpected duckduckgo.com URL: {}",
                result.url
            );
        }
    }

    #[test]
    fn rejects_non_http_relative_and_junk_links() {
        assert_eq!(decode_ddg_link("javascript:alert(1)"), None);
        assert_eq!(decode_ddg_link("/relative/path"), None);
        assert_eq!(decode_ddg_link("relative/path"), None);
        assert_eq!(decode_ddg_link("not a valid url"), None);
        assert_eq!(decode_ddg_link("//duckduckgo.com/l/?rut=abc"), None);
    }
}
