# Book Tracker TUI

A terminal user interface (TUI) application built with Rust for tracking reading progress, managing a reading list, and visualizing reading statistics.

## Features

* 
**Library Management**: Track books that are "To Read", "In Progress", or "Finished".


* 
**Progress Tracking**: Update current pages, modify total page counts, and log reading sessions automatically.


* 
**Dashboard**: View global statistics including pages read this month, this year, and overall reading speed.


* 
**Queue Management**: Organize your "To Read" list by moving books up and down the queue.


* 
**Automatic Persistence**: Saves your state to a `books_state.json` file and can import books from a `books.txt` file.



## Prerequisites

* Rust (latest stable version)
* Cargo

## Installation

1. Clone the repository:

```bash
git clone [repository-url]
cd [project-name]

```

2. Build the project:

```bash
cargo build --release

```

## Usage

Run the application using:

```bash
cargo run

```

### Key Bindings

* **Navigation**:
* 
**j / k**: Move selection up or down in the current list.


* 
**Tab / BackTab**: Switch focus between different panels.




* **Book Actions**:
* 
**a**: Add a new book to the library.


* 
**e**: Edit current page for the selected book (logs a session).


* 
**p**: Update current page without logging a session.


* 
**t**: Edit total pages of a book.


* 
**m**: Mark the selected book as finished.


* 
**o**: Edit reading goal (days).




* **Queue Management** (in To Read panel):
* 
**J / K**: Move book down or up in the queue.


* 
**H / L**: Move book to the very top or bottom of the queue.




* **Views**:
* 
**d**: Toggle Dashboard (Statistics).


* 
**h**: View reading history for the selected book.


* 
**!**: View system logs.


* 
**?**: Show help screen.




* **System**:
* 
**s**: Manually save current state.


* 
**l**: Reload books from `books.txt`.


* 
**q**: Quit the application.





## File Structure

* 
`src/main.rs`: Application entry point and terminal setup.


* 
`src/app.rs`: Main application logic and event handling.


* 
`src/state.rs`: Data structures (Book, Session, Stats) and persistence logic.


* 
`src/ui.rs`: TUI rendering logic using Ratatui.


* 
`src/events.rs`: Input and tick event management.



## Dependencies

* 
**ratatui**: TUI framework.


* 
**crossterm**: Terminal manipulation and event handling.


* 
**serde / serde_json**: Data serialization for saving progress.


* 
**chrono**: Date and time management.


![Main Screen](screenshot0.png)
![Book information](screenshot1.png)

