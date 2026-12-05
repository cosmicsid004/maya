# Maya

### A web beyond illusions.

Maya is a terminal-based web browsing and reading experiment written in Rust. It aims to make exploring the internet from the command line feel less like navigating a traditional browser and more like reading.

Instead of overwhelming the user with visual clutter, Maya focuses on search, content extraction, and a keyboard-driven terminal experience.

The goal is simple: **bring the essential parts of the web into a distraction-free terminal environment.**

---

## Overview

Modern browsers are powerful, but they also bring considerable visual and functional complexity. Maya explores a different approach: a lightweight, terminal-native way to discover and read web content.

Built with Rust, Maya combines web search, HTTP requests, HTML parsing, and terminal UI components into a single application.

## Features

- **Terminal-native interface:** A text-based browsing experience powered by Ratatui.
- **Web search:** DuckDuckGo search integration.
- **Article extraction:** Fetches web pages and extracts readable content from HTML.
- **Structured content rendering:** Represents headings, paragraphs, list items, and images as readable blocks.
- **Keyboard-oriented interaction:** Designed around terminal navigation rather than a conventional graphical browser.
- **Rust-powered architecture:** Uses Rust's ecosystem for networking, parsing, and terminal rendering.

## Tech Stack

| Technology          | Purpose                                 |
| ------------------- | --------------------------------------- |
| Rust (Edition 2024) | Core application                        |
| Ratatui             | Terminal user interface                 |
| Crossterm           | Terminal input and event handling       |
| Reqwest             | HTTP requests                           |
| Scraper             | HTML parsing                            |
| dom_smoothie        | Readability-oriented content extraction |
| Textwrap            | Text formatting                         |
| url                 | URL parsing and handling                |

## Architecture

Maya is organized into focused modules:

```text
maya/
├── src/
│   ├── main.rs       # Application entry point
│   ├── config.rs     # HTTP configuration
│   ├── reader.rs     # Web page retrieval and extraction
│   ├── search.rs     # Search provider integration
│   └── tui.rs        # Terminal interface
│
├── tests/            # Test suite
├── Cargo.toml        # Dependencies and package metadata
└── README.md
```

### Core Components

**Search**

Provides a search abstraction through the `SearchProvider` interface, with DuckDuckGo as the current provider.

**Reader**

Handles retrieving web pages and converting extracted content into structured article blocks.

**Terminal UI**

Provides the interactive terminal experience using Ratatui and Crossterm.

**Configuration**

Centralizes HTTP request configuration, including request timeouts and user-agent settings.

## Getting Started

### Prerequisites

- Rust toolchain compatible with Rust 2024 Edition
- Cargo
- An internet connection for web search and page retrieval

Install Rust using [rustup](https://rustup.rs/) if it isn't already installed.

### Installation

Clone the repository:

```bash
git clone https://github.com/cosmicsid004/maya.git
cd maya
```

Build the project:

```bash
cargo build --release
```

Run Maya:

```bash
cargo run --release
```

## Development

Run the application in development mode:

```bash
cargo run
```

Run the test suite:

```bash
cargo test
```

Check the project for compilation issues:

```bash
cargo check
```

Format the code:

```bash
cargo fmt
```

Run Clippy:

```bash
cargo clippy --all-targets --all-features
```

## Project Roadmap

Maya is an evolving project. Its long-term direction is to explore a more intentional way of interacting with the web through the terminal.

Potential areas of development include:

- [ ] Improved keyboard-driven navigation.
- [ ] Better article extraction and formatting.
- [ ] Search result navigation.
- [ ] Reading history and bookmarks.
- [ ] Configurable content filtering.
- [ ] Improved handling of images, links, and long-form articles.
- [ ] A more refined, distraction-free browsing experience.

These are planned development directions, not claims about currently implemented functionality.

## Contributing

Contributions, ideas, bug reports, and suggestions are welcome.

1. Fork the repository.
2. Create a feature branch.
3. Make your changes.
4. Run the test suite.
5. Open a pull request describing your changes.

## Philosophy

The web doesn't always need another interface full of things competing for attention.

Sometimes, all you need is a search box, a page, and the freedom to read.

**Maya: A web beyond illusions.**

---

Built with Rust by [cosmicsid004](https://github.com/cosmicsid004).
