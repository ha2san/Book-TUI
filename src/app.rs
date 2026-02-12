use crate::state::{AppState, BookStatus};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;
use chrono::Local;

#[derive(Debug, PartialEq)]
pub enum InputMode {
    Normal,
    EditingPage,
    EditingTotalPages,
    AddingBook,
    Help,
    ViewingHistory,
    Dashboard,
    ViewingLogs,
    EditingGoalDays,
}

#[derive(Debug, PartialEq)]
pub enum RightPanelMode {
    ToRead,
    Finished,
}

pub struct App {
    pub state: AppState,
    pub should_quit: bool,
    pub input_mode: InputMode,
    pub input_buffer: String,
    pub selected_book: Option<usize>,
    pub selected_to_read_index: Option<usize>,
    pub messages: Vec<String>,
    pub logs: Vec<String>,
    pub editing_book: Option<String>,
    pub right_panel_mode: RightPanelMode,
    pub viewing_history_for: Option<String>,
}

impl App {
    pub fn new() -> Self {
        Self {
            state: AppState::new(),
            should_quit: false,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            selected_book: None,
            selected_to_read_index: None,
            messages: Vec::new(),
            logs: Vec::new(),
            editing_book: None,
            right_panel_mode: RightPanelMode::ToRead,
            viewing_history_for: None,
        }
    }

    pub fn load_books(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.state.load_books_from_txt("books.txt")?;
        self.add_message("Livres chargés depuis books.txt".to_string());
        Ok(())
    }

    pub fn load_state(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if let Ok(loaded_state) = AppState::load_from_file() {
            self.state = loaded_state;
            self.add_message("État précédent chargé".to_string());
        }
        Ok(())
    }

    pub fn save_state(&self) -> io::Result<()> {
        self.state.save_to_file().map_err(|e| {
            io::Error::new(
                io::ErrorKind::Other,
                format!("Erreur de sauvegarde: {}", e),
            )
        })
    }

    /// Sauvegarde automatique silencieuse : seul un échec est signalé dans les messages.
    fn autosave(&mut self) {
        if let Err(e) = self.save_state() {
            self.add_message(format!("Autosave error: {}", e));
        }
    }

    pub fn update_current_books(&mut self) {
        let current_books = self.state.get_current_books();
        let current_count = current_books.len();
        let needed = self.state.current_slice_size;

        if current_count < needed {
            let books_to_add: Vec<String> = self.state.get_to_read_books()
                .iter()
                .take(needed - current_count)
                .map(|book| book.title.clone())
                .collect();

            for book_title in books_to_add {
                self.add_message(format!(
                    "Ajout du livre '{}' à la liste en cours",
                    book_title
                ));
                self.prompt_for_pages(&book_title);
            }
        } else if current_count > needed {
            let books_to_remove = current_count - needed;
            let current_books_titles: Vec<String> = current_books
                .iter()
                .map(|book| book.title.clone())
                .collect();

            for book_title in current_books_titles.iter().rev().take(books_to_remove) {
                if let Some(global_idx) = self.state.all_books.iter().position(|b| &b.title == book_title) {
                    self.state.mark_as_to_read(global_idx);
                    self.add_message(format!(
                            "Livre '{}' retiré de la liste en cours (tranche réduite)",
                            book_title
                    ));
                }
            }

            let new_current_count = self.state.get_current_books().len();
            if let Some(selected) = self.selected_book {
                if selected >= new_current_count && new_current_count > 0 {
                    self.selected_book = Some(new_current_count - 1);
                } else if new_current_count == 0 {
                    self.selected_book = None;
                }
            }
        }
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) {
        match self.input_mode {
            InputMode::Normal => self.handle_normal_mode(key),
            InputMode::EditingPage => self.handle_editing_mode(key),
            InputMode::EditingTotalPages => self.handle_editing_total_pages_mode(key),
            InputMode::AddingBook => self.handle_adding_book_mode(key),
            InputMode::Help => self.handle_help_mode(key),
            InputMode::ViewingHistory => self.handle_history_mode(key),
            InputMode::Dashboard => self.handle_dashboard_mode(key),
            InputMode::ViewingLogs => self.handle_logs_mode(key),
            InputMode::EditingGoalDays => self.handle_editing_goal_days_mode(key),
        }
    }

    fn handle_normal_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.should_quit = true,
            KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Char('m') => self.mark_as_finished(),
            KeyCode::Char('e') => self.edit_current_page(),
            KeyCode::Char('p') => self.edit_current_page_without_session(),
            KeyCode::Char('t') => self.edit_total_pages(),
            KeyCode::Char('o') => self.edit_goal_days(),
            KeyCode::Char('a') => self.start_adding_book(),
            KeyCode::Char('?') => self.input_mode = InputMode::Help,
            KeyCode::Char('h') => self.view_reading_history(),
            KeyCode::Char('!') => self.input_mode = InputMode::ViewingLogs,
            KeyCode::Char('+') | KeyCode::Char('=') => {
                if key.modifiers.contains(KeyModifiers::SHIFT) || key.code == KeyCode::Char('+') {
                    self.state.increase_slice();
                    self.update_current_books();
                    self.add_message(format!("Tranche augmentée à {}", self.state.current_slice_size));
                    self.autosave();
                }
            }
            KeyCode::Char('-') => {
                self.state.decrease_slice();
                self.update_current_books();
                self.add_message(format!("Tranche diminuée à {}", self.state.current_slice_size));
                self.autosave();
            }
            KeyCode::Char('l') => {
                if let Err(e) = self.load_books() {
                    self.add_message(format!("Erreur: {}", e));
                } else {
                    self.autosave();
                }
            }
            KeyCode::Char('s') => {
                if let Err(e) = self.save_state() {
                    self.add_message(format!("Erreur: {}", e));
                } else {
                    self.add_message("État sauvegardé".to_string());
                }
            }
            KeyCode::Char('f') => {
                self.right_panel_mode = match self.right_panel_mode {
                    RightPanelMode::ToRead => RightPanelMode::Finished,
                    RightPanelMode::Finished => RightPanelMode::ToRead,
                };
                self.selected_to_read_index = None;
                let mode_name = match self.right_panel_mode {
                    RightPanelMode::ToRead => "À lire",
                    RightPanelMode::Finished => "Terminés",
                };
                self.add_message(format!("Affichage du panneau : {}", mode_name));
            }
            KeyCode::Char('J') => {
                if self.right_panel_mode == RightPanelMode::ToRead {
                    self.move_to_read_down();
                }
            }
            KeyCode::Char('K') => {
                if self.right_panel_mode == RightPanelMode::ToRead {
                    self.move_to_read_up();
                }
            }
            KeyCode::Char('H') => {
                if self.right_panel_mode == RightPanelMode::ToRead {
                    self.move_to_read_to_top();
                }
            }
            KeyCode::Char('L') => {
                if self.right_panel_mode == RightPanelMode::ToRead {
                    self.move_to_read_to_bottom();
                }
            }
            KeyCode::Char('d') => self.input_mode = InputMode::Dashboard,
            KeyCode::Tab => {
                if let Some(index) = self.selected_to_read_index {
                    let new_index = index + 1;
                    let max_index = match self.right_panel_mode {
                        RightPanelMode::ToRead => self.state.get_to_read_books().len(),
                        RightPanelMode::Finished => self.state.get_finished_books().len(),
                    };
                    if new_index < max_index {
                        self.selected_to_read_index = Some(new_index);
                    } else {
                        self.selected_to_read_index = Some(0);
                    }
                } else if match self.right_panel_mode {
                    RightPanelMode::ToRead => !self.state.get_to_read_books().is_empty(),
                    RightPanelMode::Finished => !self.state.get_finished_books().is_empty(),
                } {
                    self.selected_to_read_index = Some(0);
                }
            }
            KeyCode::BackTab => {
                if let Some(index) = self.selected_to_read_index {
                    if index > 0 {
                        self.selected_to_read_index = Some(index - 1);
                    } else {
                        let max_index = match self.right_panel_mode {
                            RightPanelMode::ToRead => self.state.get_to_read_books().len(),
                            RightPanelMode::Finished => self.state.get_finished_books().len(),
                        };
                        if max_index > 0 {
                            self.selected_to_read_index = Some(max_index - 1);
                        }
                    }
                } else if match self.right_panel_mode {
                    RightPanelMode::ToRead => !self.state.get_to_read_books().is_empty(),
                    RightPanelMode::Finished => !self.state.get_finished_books().is_empty(),
                } {
                    let max_index = match self.right_panel_mode {
                        RightPanelMode::ToRead => self.state.get_to_read_books().len(),
                        RightPanelMode::Finished => self.state.get_finished_books().len(),
                    };
                    self.selected_to_read_index = Some(max_index - 1);
                }
            }
            _ => {}
        }
    }

    fn handle_editing_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                if let Some(book_title) = &self.editing_book {
                    if let Ok(page) = self.input_buffer.parse::<u32>() {
                        self.state.update_current_page(book_title, page);
                        self.add_message(format!("Page actuelle mise à jour pour '{}': {}", book_title, page));
                        self.autosave();
                    }
                    self.editing_book = None;
                    self.input_buffer.clear();
                    self.input_mode = InputMode::Normal;
                }
            }
            KeyCode::Esc => {
                self.editing_book = None;
                self.input_buffer.clear();
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Char(c) => {
                if c.is_numeric() {
                    self.input_buffer.push(c);
                }
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            _ => {}
        }
    }

    fn handle_editing_total_pages_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                if let Some(book_title) = &self.editing_book {
                    if let Ok(total_pages) = self.input_buffer.parse::<u32>() {
                        self.state.update_total_pages(book_title, total_pages);
                        self.add_message(format!("Nombre total de pages mis à jour pour '{}': {}", book_title, total_pages));
                        self.autosave();
                    }
                    self.editing_book = None;
                    self.input_buffer.clear();
                    self.input_mode = InputMode::Normal;
                }
            }
            KeyCode::Esc => {
                self.editing_book = None;
                self.input_buffer.clear();
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Char(c) => {
                if c.is_numeric() {
                    self.input_buffer.push(c);
                }
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            _ => {}
        }
    }

    fn handle_editing_goal_days_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                if let Some(book_title) = &self.editing_book {
                    if let Ok(goal_days) = self.input_buffer.parse::<u32>() {
                        if goal_days > 0 {
                            self.state.update_goal_days(book_title, goal_days);
                            self.add_message(format!("Objectif mis à jour pour '{}': {} jours", book_title, goal_days));
                            self.autosave();
                        } else {
                            self.add_message("L'objectif doit être supérieur à 0 jours".to_string());
                        }
                    }
                    self.editing_book = None;
                    self.input_buffer.clear();
                    self.input_mode = InputMode::Normal;
                }
            }
            KeyCode::Esc => {
                self.editing_book = None;
                self.input_buffer.clear();
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Char(c) => {
                if c.is_numeric() {
                    self.input_buffer.push(c);
                }
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            _ => {}
        }
    }

    fn handle_adding_book_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                if !self.input_buffer.trim().is_empty() {
                    self.state.add_book(self.input_buffer.trim().to_string());
                    self.add_message(format!("Livre ajouté: {}", self.input_buffer.trim()));
                    self.autosave();
                    self.input_buffer.clear();
                    self.input_mode = InputMode::Normal;
                }
            }
            KeyCode::Esc => {
                self.input_buffer.clear();
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Char(c) => {
                self.input_buffer.push(c);
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            _ => {}
        }
    }

    fn handle_help_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('h') => {
                self.input_mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    fn handle_history_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('h') => {
                self.input_mode = InputMode::Normal;
                self.viewing_history_for = None;
            }
            KeyCode::Char('c') => {
                if let Some(title) = self.viewing_history_for.clone() {
                    self.state.compress_book_history(&title);
                    self.add_message(format!("Historique fusionné par jour pour '{}'", title));
                    self.autosave();
                }
            }
            _ => {}
        }
    }

    fn handle_dashboard_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('d') | KeyCode::Char('q') => {
                self.input_mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    fn handle_logs_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('!') | KeyCode::Char('q') => {
                self.input_mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    fn move_selection(&mut self, delta: i32) {
        let current_books = self.state.get_current_books();
        if !current_books.is_empty() {
            let current_index = self.selected_book.unwrap_or(0) as i32;
            let new_index = (current_index + delta).rem_euclid(current_books.len() as i32);
            self.selected_book = Some(new_index as usize);
        }
    }

    fn mark_as_finished(&mut self) {
        if let Some(index) = self.selected_book {
            let current_books_titles: Vec<String> = self.state
                .get_current_books()
                .iter()
                .map(|b| b.title.clone())
                .collect();
            if let Some(book_title) = current_books_titles.get(index) {
                if let Some(global_idx) = self.state.all_books.iter().position(|b| &b.title == book_title) {
                    self.state.mark_as_finished(global_idx);
                    self.add_message(format!("Livre '{}' marqué comme terminé", book_title));
                    self.update_current_books();
                    self.autosave();

                    let new_current = self.state.get_current_books();
                    if !new_current.is_empty() {
                        self.selected_book = Some(index.min(new_current.len() - 1));
                    } else {
                        self.selected_book = None;
                    }
                }
            }
        }
    }

    fn edit_current_page_without_session(&mut self){
        if let Some(index) = self.selected_book {
            let current_books: Vec<_> = self.state.get_current_books();
            if let Some(book) = current_books.get(index) {
                self.editing_book = Some(book.title.clone());
                self.input_mode = InputMode::EditingPage;
                self.input_buffer.clear();

                if let BookStatus::InProgress { current_page, .. } = book.status {
                    self.input_buffer = current_page.to_string();
                }
            }
        }
    }

    fn edit_current_page(&mut self) {
        if let Some(index) = self.selected_book {
            let current_books: Vec<_> = self.state.get_current_books();
            if let Some(book) = current_books.get(index) {
                self.editing_book = Some(book.title.clone());
                self.input_mode = InputMode::EditingPage;
                self.input_buffer.clear();

                if let BookStatus::InProgress { current_page, .. } = book.status {
                    self.input_buffer = current_page.to_string();
                }
            }
        }
    }

    fn edit_total_pages(&mut self) {
        if let Some(index) = self.selected_book {
            let current_books: Vec<_> = self.state.get_current_books();
            if let Some(book) = current_books.get(index) {
                self.editing_book = Some(book.title.clone());
                self.input_mode = InputMode::EditingTotalPages;
                self.input_buffer.clear();

                self.input_buffer = book.total_pages.to_string();
            }
        }
    }

    fn edit_goal_days(&mut self) {
        if let Some(index) = self.selected_book {
            let current_books: Vec<_> = self.state.get_current_books();
            if let Some(book) = current_books.get(index) {
                self.editing_book = Some(book.title.clone());
                self.input_mode = InputMode::EditingGoalDays;
                self.input_buffer.clear();

                self.input_buffer = book.goal_days.to_string();
                self.add_message(format!("Modification de l'objectif pour '{}' (actuel: {} jours)", book.title, book.goal_days));
            }
        }
    }

    fn start_adding_book(&mut self) {
        self.input_mode = InputMode::AddingBook;
        self.input_buffer.clear();
    }

    fn view_reading_history(&mut self) {
        if let Some(index) = self.selected_book {
            let current_books: Vec<_> = self.state.get_current_books();
            if let Some(book) = current_books.get(index) {
                self.viewing_history_for = Some(book.title.clone());
                self.input_mode = InputMode::ViewingHistory;
                self.add_message(format!("Affichage de l'historique de lecture pour '{}'", book.title));
            }
        }
    }

    fn prompt_for_pages(&mut self, book_title: &str) {
        if let Some(index) = self.state.all_books.iter().position(|b| b.title == book_title) {
            self.state.mark_as_in_progress(index, 300);
            self.add_message(format!(
                    "'{}' ajouté avec 300 pages (modifiable avec 't')",
                    book_title
            ));
        }
    }

    fn add_message(&mut self, message: String) {
        self.messages.push(message.clone());
        if self.messages.len() > 5 {
            self.messages.remove(0);
        }

        let timestamp = Local::now().format("%H:%M:%S");
        self.logs.push(format!("{} | {}", timestamp, message));
    }

    fn move_to_read_down(&mut self) {
        if let Some(index) = self.selected_to_read_index {
            let book_info = {
                let to_read_books = self.state.get_to_read_books();
                if let Some(book) = to_read_books.get(index) {
                    Some((book.title.clone(), index))
                } else {
                    None
                }
            };
            if let Some((book_title, _)) = book_info {
                if let Some(global_idx) = self.state.all_books.iter().position(|b| b.title == book_title) {
                    self.state.move_to_read_down(global_idx);
                    self.add_message(format!("'{}' déplacé vers le bas", book_title));
                    self.autosave();

                    let new_count = self.state.get_to_read_books().len();
                    if new_count > 0 {
                        if index < new_count - 1 {
                            self.selected_to_read_index = Some(index + 1);
                        } else {
                            self.selected_to_read_index = Some(new_count - 1);
                        }
                    }
                }
            }
        }
    }

    fn move_to_read_up(&mut self) {
        if let Some(index) = self.selected_to_read_index {
            let book_info = {
                let to_read_books = self.state.get_to_read_books();
                if let Some(book) = to_read_books.get(index) {
                    Some((book.title.clone(), index))
                } else {
                    None
                }
            };
            if let Some((book_title, _)) = book_info {
                if let Some(global_idx) = self.state.all_books.iter().position(|b| b.title == book_title) {
                    self.state.move_to_read_up(global_idx);
                    self.add_message(format!("'{}' déplacé vers le haut", book_title));
                    self.autosave();

                    let new_count = self.state.get_to_read_books().len();
                    if new_count > 0 {
                        if index > 0 {
                            self.selected_to_read_index = Some(index - 1);
                        } else {
                            self.selected_to_read_index = Some(0);
                        }
                    }
                }
            }
        }
    }

    fn move_to_read_to_top(&mut self) {
        if let Some(index) = self.selected_to_read_index {
            let book_info = {
                let to_read_books = self.state.get_to_read_books();
                if let Some(book) = to_read_books.get(index) {
                    Some(book.title.clone())
                } else {
                    None
                }
            };
            if let Some(book_title) = book_info {
                if let Some(global_idx) = self.state.all_books.iter().position(|b| b.title == book_title) {
                    self.state.move_to_read_to_top(global_idx);
                    self.add_message(format!("'{}' déplacé tout en haut", book_title));
                    self.autosave();
                    self.selected_to_read_index = Some(0);
                }
            }
        }
    }

    fn move_to_read_to_bottom(&mut self) {
        if let Some(index) = self.selected_to_read_index {
            let book_info = {
                let to_read_books = self.state.get_to_read_books();
                if let Some(book) = to_read_books.get(index) {
                    Some(book.title.clone())
                } else {
                    None
                }
            };
            if let Some(book_title) = book_info {
                if let Some(global_idx) = self.state.all_books.iter().position(|b| b.title == book_title) {
                    self.state.move_to_read_to_bottom(global_idx);
                    let new_count = self.state.get_to_read_books().len();
                    self.add_message(format!("'{}' déplacé tout en bas", book_title));
                    self.autosave();
                    if new_count > 0 {
                        self.selected_to_read_index = Some(new_count - 1);
                    }
                }
            }
        }
    }
}
