// reader/extract.rs

use dom_smoothie::Readability; //extracts the main readable article from a webpage.
use scraper::{Html, Selector};
use url::Url;

use crate::reader::{
    ReaderError,
    article::{Article, Block},
};

pub(super) fn blocks_from_html(html: &str) -> Vec<Block> {
    let document = Html::parse_fragment(html);

    let selector = Selector::parse("h1, h2, h3, h4, h5, h6, p, li, img").expect("valid selector");

    document
        .select(&selector)
        .filter_map(|el| {
            let tag = el.value().name();

            match tag {
                "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                    let level = tag[1..].parse::<u8>().unwrap();
                    let text = el.text().collect::<String>().trim().to_string();

                    Some(Block::Heading { level, text })
                }

                "p" => {
                    let text = el.text().collect::<String>().trim().to_string();

                    if text.is_empty() {
                        None
                    } else {
                        Some(Block::Paragraph(text))
                    }
                }

                "li" => {
                    let text = el.text().collect::<String>().trim().to_string();
                    Some(Block::ListItem(text))
                }

                "img" => {
                    let src = el.value().attr("src")?;

                    Some(Block::Image {
                        alt: el.value().attr("alt").unwrap_or("").to_string(),
                        src: src.to_string(),
                    })
                }

                _ => None,
            }
        })
        .collect()
}

pub fn extract(html: &str, url: &str) -> Result<Article, ReaderError> {
    let parsed_url = Url::parse(url).map_err(|_| ReaderError::InvalidUrl(url.to_string()))?;

    if !matches!(parsed_url.scheme(), "http" | "https") {
        return Err(ReaderError::InvalidUrl(url.to_string()));
    }

    let mut readability = Readability::new(html, Some(url), None)
        .map_err(|e| ReaderError::Extraction(e.to_string()))?;

    let readable = readability
        .parse()
        .map_err(|e| ReaderError::Extraction(e.to_string()))?;

    let blocks = blocks_from_html(&readable.content);

    Ok(Article {
        title: readable.title,
        url: parsed_url.to_string(),
        blocks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_heading_paragraph_list_and_image() {
        let html = r#"
            <h1>My Article</h1>
            <p>Hello world.</p>
            <ul><li>First item</li></ul>
            <img src="/image.png" alt="An image">
        "#;

        let blocks = blocks_from_html(html);

        assert_eq!(
            blocks,
            vec![
                Block::Heading {
                    level: 1,
                    text: "My Article".to_string(),
                },
                Block::Paragraph("Hello world.".to_string()),
                Block::ListItem("First item".to_string()),
                Block::Image {
                    alt: "An image".to_string(),
                    src: "/image.png".to_string(),
                },
            ]
        );
    }

    #[test]
    fn skips_empty_paragraph() {
        let html = "<p></p><p>   </p><p>Keep this</p>";

        let blocks = blocks_from_html(html);

        assert_eq!(blocks, vec![Block::Paragraph("Keep this".to_string())]);
    }

    #[test]
    fn nested_paragraph_inside_list_item_produces_duplicates() {
        let html = "<li><p>text</p></li>";

        let blocks = blocks_from_html(html);

        // Known limitation: both the <li> and nested <p> match.
        assert_eq!(
            blocks,
            vec![
                Block::ListItem("text".to_string()),
                Block::Paragraph("text".to_string()),
            ]
        );
    }
}

#[test]
fn extracts_real_ownership_article() {
    let html = include_str!("../../tests/fixtures/ownership.html");

    let article = extract(
        html,
        "https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html",
    )
    .expect("should extract the ownership article");

    assert!(!article.title.trim().is_empty());
    assert!(article.blocks.len() > 10);

    assert!(
        article
            .blocks
            .iter()
            .filter_map(Block::text)
            .all(|text| !text.contains("<script")),
        "A block contains script markup"
    );
}
