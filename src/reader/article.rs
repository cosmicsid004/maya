// reader/Article.rs

use core::fmt;

use crate::reader::ReaderError;
use url::Url;

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph(String),
    ListItem(String),
    Image { alt: String, src: String },
}

impl Block {
    pub fn text(&self) -> Option<&str> {
        match self {
            Block::Heading { text, .. } => Some(text),
            Block::Paragraph(text) => Some(text),
            Block::ListItem(text) => Some(text),
            Block::Image { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Article {
    pub title: String,
    pub url: String,
    pub blocks: Vec<Block>,
}

pub fn longest_paragraph(blocks: &[Block]) -> Option<&str> {
    blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph(text) => Some(text.as_str()),
            _ => None,
        })
        .max_by_key(|text| text.len())
}

fn heading_or<'a>(block: &'a Block, fallback: &'a str) -> &'a str {
    block.text().unwrap_or(fallback)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleUrl(Url);

impl ArticleUrl {
    pub fn parse(raw: &str) -> Result<Self, ReaderError> {
        let parsed = Url::parse(raw).map_err(|_| ReaderError::InvalidUrl(raw.to_string()))?;

        if !matches!(parsed.scheme(), "http" | "https") {
            return Err(ReaderError::InvalidUrl(raw.to_string()));
        }

        Ok(Self(parsed))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl std::fmt::Display for ArticleUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heading_returns_text() {
        let block = Block::Heading {
            level: 2,
            text: "Introduction".to_string(),
        };

        assert_eq!(block.text(), Some("Introduction"));
    }

    #[test]
    fn paragraph_returns_text() {
        let block = Block::Paragraph("Hello world".to_string());

        assert_eq!(block.text(), Some("Hello world"));
    }

    #[test]
    fn list_item_returns_text() {
        let block = Block::ListItem("First item".to_string());

        assert_eq!(block.text(), Some("First item"));
    }

    #[test]
    fn image_returns_none() {
        let block = Block::Image {
            alt: "Rust logo".to_string(),
            src: "https://example.com/rust.png".to_string(),
        };

        assert_eq!(block.text(), None);
    }

    #[test]
    fn finds_longest_paragraph() {
        let blocks = vec![
            Block::Paragraph("Hi".into()),
            Block::Heading {
                level: 1,
                text: "Heading".into(),
            },
            Block::Paragraph("This is longer".into()),
        ];

        assert_eq!(longest_paragraph(&blocks), Some("This is longer"));
    }

    #[test]
    fn longest_paragraph_empty_slice() {
        assert_eq!(longest_paragraph(&[]), None);
    }

    #[test]
    fn no_paragraphs_returns_none() {
        let blocks = vec![Block::ListItem("Item".into())];

        assert_eq!(longest_paragraph(&blocks), None);
    }

    #[test]
    fn heading_or_returns_block_text() {
        let block = Block::Heading {
            level: 1,
            text: "Hello".into(),
        };

        assert_eq!(heading_or(&block, "Fallback"), "Hello");
    }

    #[test]
    fn heading_or_returns_fallback_for_image() {
        let block = Block::Image {
            alt: "Logo".into(),
            src: "logo.png".into(),
        };

        assert_eq!(heading_or(&block, "Fallback"), "Fallback");
    }

    #[test]
    fn accepts_http_and_https_urls() {
        let https_url = ArticleUrl::parse("https://example.com/a").expect("https should be valid");
        let http_url = ArticleUrl::parse("http://example.com").expect("http should be valid");

        assert_eq!(https_url.as_str(), "https://example.com/a");
        assert_eq!(http_url.as_str(), "http://example.com/");
    }

    #[test]
    fn rejects_disallowed_schemes_and_invalid_urls() {
        let bad_inputs = [
            "ftp://x",
            "file:///etc/passwd",
            "javascript:alert(1)",
            "not a url",
            "",
        ];

        for raw in bad_inputs {
            let err = ArticleUrl::parse(raw).unwrap_err();
            assert!(
                matches!(err, ReaderError::InvalidUrl(_)),
                "expected InvalidUrl for input {raw:?}, got {err:?}"
            );
        }
    }

    #[test]
    fn normalises_url_in_as_str_and_to_string() {
        let url = ArticleUrl::parse("https://example.com").expect("valid https url");

        assert_eq!(url.as_str(), "https://example.com/");
        assert_eq!(url.to_string(), "https://example.com/");
    }
}
