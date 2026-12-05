// app.rs: the state, plus what each key does to it (no drawing)

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::widgets::ListState;

use crate::reader::{self, Article};
use crate::search::{DuckDuckGoProvider, SearchProvider, SearchResult};

#[derive(Clone, Copy, PartialEq)]
pub enum Screen {
    Search, // type query
    Results, // picking a result
    Reader, // reading a article
}

pub enum Pending {
    Search(String),
    Open(String),
}

pub struct App {
    pub screen: Screen,
    pub query: String,
    pub results: Vec<SearchResult>,
    pub list_state: ListState, // highlighted result
    pub article: Option<Article>,
    pub scroll: u16, // firrst visible line of article
    pub view_height: u16, // set by ui for page up/down
    pub status: String, // Loading....
    pub pending: Option<Pending>,
    pub should_quit: bool,
    provider: DuckDuckGoProvider,
}

impl App {
    pub fn new(provider: DuckDuckGoProvider) -> Self {
        Self {
            screen: Screen::Search,
            query: String::new(),
            results: Vec::new(),
            list_state: ListState::default(),
            article: None,
            scroll: 0,
            view_height: 0,
            status: String::new(),
            pending: None,
            should_quit: false,
            provider,
        }
    }

    pub fn on_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        self.status.clear();
        match self.screen {
            Screen::Search => self.key_search(key.code),
            Screen::Results => self.key_results(key.code),
            Screen::Reader => self.key_reader(key.code),
        }
    }

    fn key_search(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char(c) => self.query.push(c),
            KeyCode::Backspace => {
                self.query.pop();
            }
            KeyCode::Enter if !self.query.trim().is_empty() => {
                self.pending = Some(Pending::Search(self.query.clone()));
                self.status = "Searching....".into();
            }
            KeyCode::Esc => {
                if self.results.is_empty() {
                    self.should_quit = true;
                } else {
                    self.screen = Screen::Results;
                }
            }
            _ => {}
        }
    }

    fn key_results(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('j') | KeyCode::Down => self.move_selection(1),
            KeyCode::Char('k') | KeyCode::Up => self.move_selection(-1),
            KeyCode::Enter => {
                if let Some(i) = self.list_state.selected() {
                    self.pending = Some(Pending::Open(self.results[i].url.clone()));
                    self.status = "Loading....".into();
                }
            }
            KeyCode::Char('/') => self.screen = Screen::Search,
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }

    fn key_reader(&mut self, code: KeyCode) {
        let page = self.view_height.saturating_sub(1).max(1);
        match code {
            KeyCode::Char('j') | KeyCode::Down => self.scroll = self.scroll.saturating_add(1),
            KeyCode::Char('k') | KeyCode::Up => self.scroll = self.scroll.saturating_sub(1),
            KeyCode::Char(' ') | KeyCode::PageDown => self.scroll = self.scroll.saturating_add(page),
            KeyCode::Char('b') | KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(page),
            KeyCode::Char('g') => self.scroll = 0,
            KeyCode::Char('G') => self.scroll = u16::MAX, // UI clamps it to real bottom
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Backspace => self.screen = Screen::Results,
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: isize) {
        if self.results.is_empty() {
            return
        }
        let current = self.list_state.selected().unwrap_or(0) as isize;
        let next = (current + delta).clamp(0, self.results.len() as isize - 1);
        self.list_state.select(Some(next as usize));
    }

    pub fn run_pending(&mut self) {
        match self.pending.take() {
            Some(Pending::Search(query)) => match self.provider.search(&query) {
                Ok(results) if results.is_empty() => self.status = "No results".into(),
                Ok(results) => {
                    self.results = results;
                    self.list_state.select(Some(0));
                    self.screen = Screen::Results;
                    self.status.clear();
                }
                Err(e) => self.status = e.to_string(),
            },

            Some(Pending::Open(url)) => match reader::fetch(&url) {
                Ok(article) => {
                    self.article = Some(article);
                    self.scroll = 0;
                    self.screen = Screen::Reader;
                    self.status.clear();
                }
                Err(e) => self.status = e.to_string(),
            },
            None => {}
        }
    }
}