// ui.rs: drawing only (never changes anything important)

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{
        Block, BorderType, Borders, List, ListItem, Padding, Paragraph, Scrollbar,
        ScrollbarOrientation, ScrollbarState,
    },
};

use super::app::{App, Screen};
use crate::reader::{Article, Block as ArticleBlock};

const COLUMN_WIDTH: u16 = 80;
const ACCENT: Color = Color::Cyan;
const HIGHLIGHT: Color = Color::Yellow;
const MUTED: Color = Color::DarkGray;

fn dim() -> Style {
    Style::new().fg(MUTED)
}

fn bold() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let [content, status] =
        Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(frame.area());

    let column = centered(content, COLUMN_WIDTH);

    match app.screen {
        Screen::Search => draw_search(frame, app, column),
        Screen::Results => draw_results(frame, app, column),
        Screen::Reader => draw_reader(frame, app, column),
    }

    draw_status(frame, app, centered(status, COLUMN_WIDTH));
}

/// A column of at most `max_width`, horizontally centered.
fn centered(area: Rect, max_width: u16) -> Rect {
    let width = area.width.min(max_width);
    let x = area.x + (area.width - width) / 2;
    Rect::new(x, area.y, width, area.height)
}

fn draw_search(frame: &mut Frame, app: &App, area: Rect) {
    // Vertically center the search block with a slight upward bias
    let [_, center, _] = Layout::vertical([
        Constraint::Fill(2),
        Constraint::Length(7),
        Constraint::Fill(3),
    ])
    .areas(area);

    let [title_area, input_area] =
        Layout::vertical([Constraint::Length(3), Constraint::Length(3)]).areas(center);

    let title = Paragraph::new(vec![
        Line::from(Span::styled("maya", bold().fg(ACCENT))),
        Line::from(Span::styled("minimal terminal reader", dim())),
    ]);
    frame.render_widget(title, title_area);

    let input_block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(ACCENT))
        .padding(Padding::horizontal(1));

    let prompt = Line::from(vec![
        Span::styled("❯ ", Style::new().fg(ACCENT).add_modifier(Modifier::BOLD)),
        Span::raw(app.query.as_str()),
        Span::styled("▎", Style::new().fg(ACCENT)),
    ]);

    frame.render_widget(Paragraph::new(prompt).block(input_block), input_area);
}

fn draw_results(frame: &mut Frame, app: &mut App, area: Rect) {
    let area = area.inner(Margin::new(0, 1));
    let [header, list_area] =
        Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).areas(area);

    let count = app.results.len();
    let header_line = Line::from(vec![
        Span::styled("results for ", dim()),
        Span::styled(format!("\"{}\"", app.query), bold()),
        Span::styled(format!("  ·  {count} found"), dim()),
    ]);
    let header_block = Block::default()
        .borders(Borders::BOTTOM)
        .border_style(dim());

    frame.render_widget(Paragraph::new(header_line).block(header_block), header);

    if app.results.is_empty() {
        let empty = Paragraph::new(Line::styled(
            "No results found. Press / to start a new search.",
            dim(),
        ))
        .block(Block::default().padding(Padding::top(1)));
        frame.render_widget(empty, list_area);
        return;
    }

    let items: Vec<ListItem> = app
        .results
        .iter()
        .map(|r| {
            ListItem::new(Text::from(vec![
                Line::styled(r.title.clone(), bold()),
                Line::styled(r.url.clone(), dim()),
                Line::raw(""),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().padding(Padding::top(1)))
        .highlight_style(Style::new().fg(HIGHLIGHT).add_modifier(Modifier::BOLD))
        .highlight_symbol("▎ ");

    frame.render_stateful_widget(list, list_area, &mut app.list_state);
}

fn draw_reader(frame: &mut Frame, app: &mut App, area: Rect) {
    let Some(article) = &app.article else { return };

    let area = area.inner(Margin::new(0, 1));
    let [header, body] =
        Layout::vertical([Constraint::Length(2), Constraint::Min(1)]).areas(area);

    // Reserve 2 columns on the right for breathing room + scrollbar
    let text_width = body.width.saturating_sub(2) as usize;
    let lines = build_lines(article, text_width);

    let max_scroll = lines
        .len()
        .saturating_sub(body.height as usize)
        .min(u16::MAX as usize) as u16;
    app.scroll = app.scroll.min(max_scroll);
    app.view_height = body.height;

    // Sticky top bar with reading progress
    let progress = if max_scroll == 0 || app.scroll == 0 {
        "Top".to_string()
    } else if app.scroll >= max_scroll {
        "Bot".to_string()
    } else {
        format!("{}%", (app.scroll as usize * 100) / max_scroll as usize)
    };

    let [title_slot, pct_slot] =
        Layout::horizontal([Constraint::Min(1), Constraint::Length(6)]).areas(header);

    let header_border = Block::default()
        .borders(Borders::BOTTOM)
        .border_style(dim());

    frame.render_widget(
        Paragraph::new(Line::styled(article.title.as_str(), dim())).block(header_border.clone()),
        title_slot,
    );
    frame.render_widget(
        Paragraph::new(Line::styled(progress, Style::new().fg(ACCENT)))
            .right_aligned()
            .block(header_border),
        pct_slot,
    );

    // Article body
    let text_area = Rect::new(body.x, body.y, body.width.saturating_sub(2), body.height);
    frame.render_widget(
        Paragraph::new(lines).scroll((app.scroll, 0)),
        text_area,
    );

    // Subtle vertical scrollbar
    if max_scroll > 0 {
        let mut scrollbar_state =
            ScrollbarState::new(max_scroll as usize).position(app.scroll as usize);
        let scrollbar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
            .thumb_symbol("┃")
            .track_symbol(Some("│"))
            .begin_symbol(None)
            .end_symbol(None)
            .thumb_style(Style::new().fg(ACCENT))
            .track_style(dim());

        frame.render_stateful_widget(scrollbar, body, &mut scrollbar_state);
    }
}

fn build_lines(article: &Article, width: usize) -> Vec<Line<'static>> {
    let width = width.max(20);
    let mut lines = Vec::new();

    // Article title + divider
    let title_style = bold().fg(ACCENT);
    push_wrapped(&mut lines, &article.title, textwrap::Options::new(width), title_style);
    lines.pop(); // replace default blank line with a rule
    lines.push(Line::styled("─".repeat(width.min(40)), dim()));
    lines.push(Line::raw(""));

    for block in &article.blocks {
        match block {
            ArticleBlock::Heading { text, .. } if !text.is_empty() => {
                let style = Style::new().fg(HIGHLIGHT).add_modifier(Modifier::BOLD);
                push_wrapped(&mut lines, text, textwrap::Options::new(width), style);
            }
            ArticleBlock::Paragraph(text) if !text.is_empty() => {
                push_wrapped(&mut lines, text, textwrap::Options::new(width), Style::new());
            }
            ArticleBlock::ListItem(text) if !text.is_empty() => {
                let opts = textwrap::Options::new(width)
                    .initial_indent("• ")
                    .subsequent_indent("  ");
                push_wrapped(&mut lines, text, opts, Style::new());
            }
            ArticleBlock::Image { alt, .. } => {
                let label = if alt.is_empty() {
                    "[image]".to_string()
                } else {
                    format!("[image: {alt}]")
                };
                let style = Style::new().fg(MUTED).add_modifier(Modifier::ITALIC);
                push_wrapped(&mut lines, &label, textwrap::Options::new(width), style);
            }
            _ => {}
        }
    }

    lines
}

fn push_wrapped(
    lines: &mut Vec<Line<'static>>,
    text: &str,
    opts: textwrap::Options,
    style: Style,
) {
    for piece in textwrap::wrap(text, opts) {
        lines.push(Line::styled(piece.into_owned(), style));
    }
    lines.push(Line::raw(""));
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let line = if !app.status.is_empty() {
        Line::from(vec![
            Span::styled("● ", Style::new().fg(ACCENT)),
            Span::raw(app.status.as_str()),
        ])
    } else {
        let hints: &[(&str, &str)] = match app.screen {
            Screen::Search => &[("enter", "search"), ("esc", "back/quit")],
            Screen::Results => &[
                ("j/k", "move"),
                ("enter", "open"),
                ("/", "new search"),
                ("q", "quit"),
            ],
            Screen::Reader => &[
                ("j/k", "scroll"),
                ("space/b", "page"),
                ("g/G", "top/bottom"),
                ("esc", "back"),
            ],
        };
        format_hints(hints)
    };

    frame.render_widget(Paragraph::new(line), area);
}

fn format_hints(hints: &[(&str, &str)]) -> Line<'static> {
    let mut spans = Vec::new();
    for (i, (key, action)) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  ·  ", dim()));
        }
        spans.push(Span::styled((*key).to_string(), bold().fg(ACCENT)));
        spans.push(Span::styled(format!(" {action}"), dim()));
    }
    Line::from(spans)
}