// Maya: A web beyond illusions

use std::io::{self, Write};

use crate::search::{DuckDuckGoProvider, SearchProvider};

mod config;
mod reader;
mod search;

use ratatui::crossterm::event::{self, Event, KeyCode};
use ratatui::widgets::Paragraph;

// enter number to pick which result you want
fn parse_choice(input: &str, max: usize) -> Option<usize> {
    let n: usize = input.trim().parse().ok()?;

    if (1..=max).contains(&n) {
        Some(n - 1)
    } else {
        None
    }
}

fn render_block(block: &reader::Block) -> String {
    match block {
        reader::Block::Heading { level, text } => {
            let hashes = "#".repeat((*level).clamp(1, 6) as usize);
            format!("{hashes} {text}")
        }
        reader::Block::Paragraph(text) => text.to_string(),
        reader::Block::ListItem(text) => format!("- {text}"),
        reader::Block::Image { alt, src } => {
            if alt.is_empty() {
                format!("[image: {src}]")
            } else {
                format!("[image: {alt} ({src})]")
            }
        }
    }
}

fn prompt(label: &str) -> Option<String> {
    print!("{label}");
    io::stdout().flush().ok()?;
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

fn show_article(article: &reader::Article) {
    println!("\n{}\n", article.title);
    for block in &article.blocks {
        println!("{}\n", render_block(block));
    }
}

fn main() -> std::io::Result<()> {
    // let provider = match DuckDuckGoProvider::new() {
    //     Ok(p) => p,
    //     Err(e) => {
    //         eprintln!("Could not start Maya: {e}");
    //         return;
    //     }
    // };

    // println!("Maya: a web beyond illusions. Type a search, or 'q' to quit.");

    // loop {
    //     let Some(query) = prompt("\nsearch> ") else { break };
    //     if query == "q" {
    //         break;
    //     }

    //     let results = match provider.search(&query) {
    //         Ok(r) if r.is_empty() => {
    //             println!("No results");
    //             continue;
    //         }
    //         Ok(r) => r,
    //         Err(e) => {
    //             println!("{e}");
    //             continue;
    //         }
    //     };

    //     for (i, r) in results.iter().enumerate() {
    //         println!("{:>2}. {}\n {}\n {}\n", i + 1, r.title, r.url, r.snippet);
    //     }

    //     let Some(input) = prompt("Open # (enter to go back)> ") else { break };
    //     if input.is_empty() {
    //         continue;
    //     }

    //     let Some(index) = parse_choice(&input, results.len()) else {
    //         println!("Pick a number from 1 to {}.", results.len());
    //         continue;
    //     };

    //     match reader::fetch(&results[index].url) {
    //         Ok(article) => show_article(&article),
    //         Err(e) => println!("Could not open page: {e}"),
    //     }
    // }

    let mut terminal = ratatui::init();
    loop {
        terminal.draw(|frame| {
            frame.render_widget(Paragraph::new("Maya. Press q to quit."), frame.area());
        })?;
        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                break;
            }
        }
    }
    ratatui::restore();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_choice_cases() {
        let cases = [
            ("1", 10, Some(0)),
            (" 3\n", 10, Some(2)),
            ("10", 10, Some(9)),
            ("0", 10, None),
            ("11", 10, None),
            ("-1", 10, None),
            ("abc", 10, None),
            ("", 10, None),
        ];
        for (input, max, expected) in cases {
            assert_eq!(parse_choice(input, max), expected, "input: {input:?}");
        }
    }

    #[test]
    fn render_block_heading() {
        let block = reader::Block::Heading {
            level: 2,
            text: "Ownership Rules".to_string(),
        };
        assert_eq!(render_block(&block), "## Ownership Rules");
    }

    #[test]
    fn render_block_paragraph() {
        let block = reader::Block::Paragraph("Values have a single owner.".to_string());
        assert_eq!(render_block(&block), "Values have a single owner.");
    }

    #[test]
    fn render_block_list_item() {
        let block = reader::Block::ListItem("Drop runs at scope end".to_string());
        assert_eq!(render_block(&block), "- Drop runs at scope end");
    }

    #[test]
    fn render_block_image() {
        let block = reader::Block::Image {
            alt: "Stack and heap".to_string(),
            src: "https://example.com/mem.png".to_string(),
        };
        assert_eq!(
            render_block(&block),
            "[image: Stack and heap (https://example.com/mem.png)]"
        );
    }
}
