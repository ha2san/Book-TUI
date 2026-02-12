# Book Tracker TUI

A terminal user interface (TUI) application built with Rust for tracking reading progress, managing a reading list, and visualizing reading statistics. Designed for readers who want a fast, keyboard-driven way to stay organized and motivated.

---

## Features

- **Library Management**  
  Maintain three book statuses: *To Read*, *In Progress*, and *Finished*.

- **Progress Tracking**  
  Update your current page, modify total pages, and automatically log each reading session with timestamps and optional notes.

- **Reading Statistics**  
  View detailed history for each book, including pages per day, remaining pages, goal tracking, and reading speed.

- **Dashboard**  
  Global overview of pages read this month, this year, overall reading speed, and total remaining pages.

- **Queue Management**  
  Rearrange your "To Read" list with simple key bindings to move books up, down, to the top, or to the bottom.

- **Automatic Persistence**  
  State is automatically saved to `books_state.json` on every change. You can also import an initial list of books from `books.txt`.

---

## Prerequisites

- Rust (latest stable version)
- Cargo (usually included with Rust)

---

## Installation

1. **Clone the repository**  
   ```bash
   git clone https://github.com/ha2san/Book-TUI.git 
   cd Book-TUI 
   ```

2. **Build the release version**  
   ```bash
   cargo build --release
   ```

The executable will be located at `target/release/book-tracker-tui` (or `book_reader` depending on your configuration).

---

## Usage

Start the application with:

```bash
cargo run
```

Or run the compiled binary directly:

```bash
./target/release/book-tracker-tui
```

### Key Bindings

All interactions are performed using the keyboard.

| Category          | Key         | Action                                                       |
|-------------------|-------------|--------------------------------------------------------------|
| **Navigation**    | `j` / `k`   | Move selection up / down in the current list                 |
|                   | `Tab`       | Switch focus between the "In Progress" and right panel       |
|                   | `Shift+Tab` | Focus previous panel                                         |
|                   | `f`         | Toggle right panel between "To Read" and "Finished"          |
| **Book Actions**  | `a`         | Add a new book (enters title)                                |
|                   | `e`         | Edit current page (logs a reading session)                   |
|                   | `p`         | Update current page without logging a session                |
|                   | `t`         | Edit total pages of the selected book                        |
|                   | `m`         | Mark the selected book as finished                          |
|                   | `o`         | Edit the reading goal (days) for the selected book           |
| **Queue Mgmt**    | `J` / `K`   | Move selected book down / up in the "To Read" list           |
| (To Read panel)   | `H` / `L`   | Move selected book to the top / bottom of the list           |
| **Views**         | `d`         | Open the global dashboard                                    |
|                   | `h`         | View the complete reading history for the selected book      |
|                   | `!`         | Display system logs (session messages)                       |
|                   | `?`         | Show the full help screen                                    |
| **System**        | `s`         | Manually save the current state to disk                      |
|                   | `l`         | Reload / merge books from `books.txt`                        |
|                   | `+` / `-`   | Increase / decrease the size of the active reading slice     |
|                   | `q`         | Quit the application                                         |

---

## File Structure

```
src/
├── main.rs          # Entry point, terminal setup, main loop
├── app.rs           # App state, input mode, event handling logic
├── state.rs         # Data structures (Book, ReadingSession, BookStatus, AppState) and persistence
├── ui.rs            # Ratatui layout and rendering functions
└── events.rs        # Event polling and channel management
```

---

## Dependencies

- [`ratatui`](https://crates.io/crates/ratatui) – TUI rendering engine
- [`crossterm`](https://crates.io/crates/crossterm) – Terminal control and event handling
- [`serde`](https://crates.io/crates/serde) + [`serde_json`](https://crates.io/crates/serde_json) – Serialization/deserialization of application state
- [`chrono`](https://crates.io/crates/chrono) – Date and time handling (with `serde` feature)

---

## Screenshots

*Main screen – active reading list and "To Read" panel*
![Main screen](screenshot0.png)

*Detailed reading history for a selected book*
![Book history](screenshot1.png)

---

## License

This project is licensed under the MIT License. See the [LICENSE](LICENSE) file for details.
