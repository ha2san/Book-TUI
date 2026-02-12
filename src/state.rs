use serde::{Deserialize, Serialize};
use std::fs;
use chrono::{DateTime, Utc, Datelike, NaiveDate};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct GlobalStats {
    pub pages_this_month: u32,
    pub pages_this_year: u32,
    pub global_average_speed: f32,
    pub total_remaining_pages: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BookStatus {
    ToRead,
    InProgress {
        current_page: u32,
        started_at: DateTime<Utc>,
    },
    Finished {
        finished_at: DateTime<Utc>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadingSession {
    pub date: DateTime<Utc>,
    pub pages_read: u32,
    pub from_page: u32,
    pub to_page: u32,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Book {
    pub title: String,
    pub status: BookStatus,
    pub reading_history: Vec<ReadingSession>,
    pub total_reading_time_minutes: u32,
    pub total_pages: u32,
    pub goal_days: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppState {
    pub all_books: Vec<Book>,
    pub current_slice_size: usize,
    #[allow(dead_code)] // Conservé pour la compatibilité JSON (chargé/sauvé mais non utilisé en lecture)
    pub last_selected_index: usize,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            all_books: Vec::new(),
            current_slice_size: 3,
            last_selected_index: 0,
        }
    }

    pub fn load_from_file() -> Result<Self, Box<dyn std::error::Error>> {
        let data = fs::read_to_string("books_state.json")?;
        let state: AppState = serde_json::from_str(&data)?;
        Ok(state)
    }

    pub fn save_to_file(&self) -> Result<(), Box<dyn std::error::Error>> {
        let data = serde_json::to_string_pretty(self)?;
        fs::write("books_state.json", data)?;
        Ok(())
    }

    pub fn get_current_books(&self) -> Vec<&Book> {
        self.all_books
            .iter()
            .filter(|book| matches!(book.status, BookStatus::InProgress { .. }))
            .collect()
    }

    pub fn get_to_read_books(&self) -> Vec<&Book> {
        self.all_books
            .iter()
            .filter(|book| matches!(book.status, BookStatus::ToRead))
            .collect()
    }

    pub fn get_finished_books(&self) -> Vec<&Book> {
        self.all_books
            .iter()
            .filter(|book| matches!(book.status, BookStatus::Finished { .. }))
            .collect()
    }

    pub fn mark_as_finished(&mut self, index: usize) {
        if let Some(book) = self.all_books.get_mut(index) {
            if let BookStatus::InProgress { .. } = book.status {
                book.status = BookStatus::Finished {
                    finished_at: Utc::now(),
                };
            }
        }
    }

    pub fn mark_as_in_progress(&mut self, index: usize, total_pages: u32) {
        if let Some(book) = self.all_books.get_mut(index) {
            book.status = BookStatus::InProgress {
                current_page: 0,
                started_at: Utc::now(),
            };
            book.total_pages = total_pages;
            book.goal_days = 10;
        }
    }

    pub fn mark_as_to_read(&mut self, index: usize) {
        if let Some(book) = self.all_books.get_mut(index) {
            book.status = BookStatus::ToRead;
            book.total_reading_time_minutes = 0;
        }
    }

    pub fn update_current_page(&mut self, book_title: &str, current_page: u32) {
        for book in &mut self.all_books {
            if book.title == book_title {
                if let BookStatus::InProgress { current_page: old_page, started_at, .. } = book.status {
                    if current_page > old_page {
                        book.reading_history.push(ReadingSession {
                            date: Utc::now(),
                            pages_read: current_page - old_page,
                            from_page: old_page,
                            to_page: current_page,
                            note: None,
                        });
                    }

                    book.status = BookStatus::InProgress {
                        current_page: current_page.min(book.total_pages),
                        started_at,
                    };
                }
            }
        }
    }

    pub fn update_total_pages(&mut self, book_title: &str, new_total_pages: u32) {
        for book in &mut self.all_books {
            if book.title == book_title {
                book.total_pages = new_total_pages;

                if let BookStatus::InProgress { current_page, started_at } = book.status {
                    book.status = BookStatus::InProgress {
                        current_page: current_page.min(new_total_pages),
                        started_at,
                    };
                }
            }
        }
    }

    pub fn update_goal_days(&mut self, book_title: &str, new_goal_days: u32) {
        for book in &mut self.all_books {
            if book.title == book_title {
                book.goal_days = new_goal_days;
            }
        }
    }

    pub fn increase_slice(&mut self) {
        self.current_slice_size += 1;
    }

    pub fn decrease_slice(&mut self) {
        if self.current_slice_size > 1 {
            self.current_slice_size -= 1;
        }
    }

    pub fn add_book(&mut self, title: String) {
        self.all_books.push(Book {
            title,
            status: BookStatus::ToRead,
            reading_history: Vec::new(),
            total_reading_time_minutes: 0,
            total_pages: 0,
            goal_days: 10,
        });
    }

    pub fn load_books_from_txt(&mut self, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(filename)?;
        for line in content.lines() {
            let title = line.trim();
            if !title.is_empty() && !self.all_books.iter().any(|b| b.title == title) {
                self.add_book(title.to_string());
            }
        }
        Ok(())
    }

    pub fn compress_book_history(&mut self, book_title: &str) {
        if let Some(book) = self.all_books.iter_mut().find(|b| b.title == book_title) {
            if book.reading_history.is_empty() {
                return;
            }

            book.reading_history.sort_by_key(|s| s.date);

            let mut new_history: Vec<ReadingSession> = Vec::new();

            for session in book.reading_history.drain(..) {
                if let Some(last) = new_history.last_mut() {
                    if last.date.date_naive() == session.date.date_naive() {
                        last.pages_read += session.pages_read;
                        last.from_page = last.from_page.min(session.from_page);
                        last.to_page = last.to_page.max(session.to_page);
                        last.date = session.date;

                        if let Some(new_note) = session.note {
                            let old_note = last.note.take().unwrap_or_default();
                            if !old_note.is_empty() {
                                last.note = Some(format!("{}; {}", old_note, new_note));
                            } else {
                                last.note = Some(new_note);
                            }
                        }
                    } else {
                        new_history.push(session);
                    }
                } else {
                    new_history.push(session);
                }
            }

            book.reading_history = new_history;
        }
    }

    pub fn move_to_read_up(&mut self, index: usize) {
        let to_read_indices: Vec<usize> = self.all_books
            .iter()
            .enumerate()
            .filter(|(_, b)| matches!(b.status, BookStatus::ToRead))
            .map(|(i, _)| i)
            .collect();
        if let Some(pos) = to_read_indices.iter().position(|&i| i == index) {
            if pos > 0 {
                let prev_index = to_read_indices[pos - 1];
                self.all_books.swap(index, prev_index);
            }
        }
    }

    pub fn move_to_read_down(&mut self, index: usize) {
        let to_read_indices: Vec<usize> = self.all_books
            .iter()
            .enumerate()
            .filter(|(_, b)| matches!(b.status, BookStatus::ToRead))
            .map(|(i, _)| i)
            .collect();
        if let Some(pos) = to_read_indices.iter().position(|&i| i == index) {
            if pos < to_read_indices.len() - 1 {
                let next_index = to_read_indices[pos + 1];
                self.all_books.swap(index, next_index);
            }
        }
    }

    pub fn move_to_read_to_top(&mut self, index: usize) {
        let to_read_indices: Vec<usize> = self.all_books
            .iter()
            .enumerate()
            .filter(|(_, b)| matches!(b.status, BookStatus::ToRead))
            .map(|(i, _)| i)
            .collect();
        if let Some(pos) = to_read_indices.iter().position(|&i| i == index) {
            if pos > 0 {
                let current_book = self.all_books.remove(index);
                let insert_position = self.all_books
                    .iter()
                    .position(|b| matches!(b.status, BookStatus::ToRead))
                    .unwrap_or(0);
                self.all_books.insert(insert_position, current_book);
            }
        }
    }

    pub fn move_to_read_to_bottom(&mut self, index: usize) {
        let to_read_indices: Vec<usize> = self.all_books
            .iter()
            .enumerate()
            .filter(|(_, b)| matches!(b.status, BookStatus::ToRead))
            .map(|(i, _)| i)
            .collect();
        if let Some(pos) = to_read_indices.iter().position(|&i| i == index) {
            if pos < to_read_indices.len() - 1 {
                let current_book = self.all_books.remove(index);
                let last_to_read_index = *to_read_indices.last().unwrap();
                let insert_position = if index < last_to_read_index {
                    last_to_read_index
                } else {
                    self.all_books.len()
                };
                self.all_books.insert(insert_position, current_book);
            }
        }
    }

    pub fn get_book_stats(&self, book_title: &str) -> Option<BookStats> {
        self.all_books.iter().find(|b| b.title == book_title).map(|book| {
            let total_pages_read: u32 = book.reading_history.iter().map(|s| s.pages_read).sum();

            let last_read_date = book.reading_history
                .iter()
                .max_by_key(|s| s.date)
                .map(|s| s.date);

            let mut distinct_days: HashSet<NaiveDate> = HashSet::new();
            for session in &book.reading_history {
                distinct_days.insert(session.date.date_naive());
            }

            let days_count = distinct_days.len() as u32;
            let pages_per_day = if days_count > 0 {
                total_pages_read as f32 / days_count as f32
            } else {
                0.0
            };

            let remaining_days = match &book.status {
                BookStatus::InProgress { current_page, .. } => {
                    let remaining_pages = book.total_pages.saturating_sub(*current_page);
                    let days_with_reading = distinct_days.len() as u32;
                    let days_left = book.goal_days.saturating_sub(days_with_reading);

                    Some(GoalInfo {
                        remaining_pages,
                        days_left,
                        goal_days: book.goal_days,
                        days_with_reading,
                    })
                }
                _ => None,
            };

            BookStats {
                total_pages_read,
                last_read_date,
                pages_per_day,
                remaining_days,
                goal_days: book.goal_days,
            }
        })
    }

    pub fn get_global_stats(&self) -> GlobalStats {
        let now = Utc::now();
        let mut pages_month = 0;
        let mut pages_year = 0;
        let mut total_pages_read = 0;
        let mut total_time = 0;
        let mut remaining_pages = 0;

        for book in &self.all_books {
            for session in &book.reading_history {
                total_pages_read += session.pages_read;
                if session.date.month() == now.month() && session.date.year() == now.year() {
                    pages_month += session.pages_read;
                }
                if session.date.year() == now.year() {
                    pages_year += session.pages_read;
                }
            }
            total_time += book.total_reading_time_minutes;
            if let BookStatus::InProgress { current_page, .. } = book.status {
                remaining_pages += book.total_pages.saturating_sub(current_page);
            }
        }

        let global_speed = if total_time > 0 {
            total_pages_read as f32 / total_time as f32
        } else {
            0.0
        };

        GlobalStats {
            pages_this_month: pages_month,
            pages_this_year: pages_year,
            global_average_speed: global_speed,
            total_remaining_pages: remaining_pages,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GoalInfo {
    pub remaining_pages: u32,
    pub days_left: u32,
    pub goal_days: u32,
    pub days_with_reading: u32,
}

#[derive(Debug, Clone)]
pub struct BookStats {
    pub total_pages_read: u32,
    pub last_read_date: Option<DateTime<Utc>>,
    pub pages_per_day: f32,
    pub remaining_days: Option<GoalInfo>,
    pub goal_days: u32,
}
