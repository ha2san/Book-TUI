use crate::app::{App, InputMode, RightPanelMode};
use crate::state::BookStatus;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Gauge, List, ListItem, Paragraph, Tabs, Wrap},
    Frame,
};

// Palette de couleurs "Modern Dark"
const COLOR_BG_ACTIVE: Color = Color::Rgb(45, 48, 59); // Bleu-gris doux
const COLOR_PRIMARY: Color = Color::Rgb(136, 192, 208); // Cyan givré
const COLOR_SUCCESS: Color = Color::Rgb(163, 190, 140); // Vert pastel
const COLOR_TEXT_DIM: Color = Color::Rgb(150, 150, 150);
const COLOR_ACCENT: Color = Color::Rgb(180, 142, 173); // Mauve
const COLOR_WARNING: Color = Color::Rgb(255, 153, 0); // Orange pour les estimations
const COLOR_GOAL: Color = Color::Rgb(255, 204, 0); // Jaune pour les objectifs

pub fn ui(f: &mut Frame, app: &App) {
    match app.input_mode {
        InputMode::Help => draw_help_screen(f),
        InputMode::ViewingHistory => draw_history_screen(f, app),
        InputMode::Dashboard => draw_dashboard_screen(f, app),
        InputMode::ViewingLogs => draw_logs_screen(f, app),
        _ => {
            draw_main_layout(f, app);
            if matches!(app.input_mode, InputMode::EditingPage | InputMode::EditingTotalPages | InputMode::AddingBook | InputMode::EditingGoalDays) {
                draw_input_modal(f, app);
            }
        }
    }
}

fn draw_main_layout(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(10),   // Main Content
            Constraint::Length(3), // Help/Quick Info
            Constraint::Length(1), // Status Bar
        ])
        .split(f.size());

    draw_header(f, app, chunks[0]);

    // Split Horizontal pour le contenu principal
    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    draw_current_books_panel(f, app, main_chunks[0]);
    draw_right_panel(f, app, main_chunks[1]);

    draw_quick_help_area(f, app, chunks[2]);
    draw_status_bar(f, app, chunks[3]);
}

fn draw_header(f: &mut Frame, _app: &App, area: Rect) {
    let title = Paragraph::new(" 📚 LIBRARY MANAGER ")
        .style(Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Color::DarkGray)));
    f.render_widget(title, area);
}

fn draw_current_books_panel(f: &mut Frame, app: &App, area: Rect) {
    let current_books = app.state.get_current_books();
    let border_color = if app.selected_book.is_some() { COLOR_PRIMARY } else { Color::DarkGray };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color))
        .title(format!(" ⚡ EN COURS ({}) ", current_books.len()));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    if current_books.is_empty() {
        let msg = Paragraph::new("Aucune lecture active.\nAppuyez sur 'a' pour ajouter un livre.")
            .style(Style::default().fg(COLOR_TEXT_DIM))
            .alignment(Alignment::Center);
        f.render_widget(msg, centered_rect(60, 20, inner_area));
        return;
    }

    let constraints: Vec<Constraint> = current_books.iter().map(|_| Constraint::Length(7)).collect();
    let card_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(constraints)
        .margin(1)
        .split(inner_area);

    for (i, (book, card_area)) in current_books.iter().zip(card_chunks.iter()).enumerate() {
        let is_selected = Some(i) == app.selected_book;
        draw_book_card(f, book, is_selected, *card_area);
    }
}

fn draw_book_card(f: &mut Frame, book: &crate::state::Book, is_selected: bool, area: Rect) {
    let style = if is_selected {
        Style::default().bg(COLOR_BG_ACTIVE)
    } else {
        Style::default()
    };

    f.render_widget(Block::default().style(style).border_type(BorderType::Rounded), area);

    if let BookStatus::InProgress { current_page, .. } = book.status {
        let progress = current_page as f64 / book.total_pages as f64;
        let remaining_pages = book.total_pages.saturating_sub(current_page);
        let percent = progress * 100.0;

        let stats = book.reading_history.iter()
            .map(|s| s.date.date_naive())
            .collect::<std::collections::HashSet<_>>()
            .len() as u32;

        let days_with_reading = stats;
        let days_left = book.goal_days.saturating_sub(days_with_reading);
        let pages_per_day_needed = if days_left > 0 {
            remaining_pages as f32 / days_left as f32
        } else if remaining_pages > 0 {
            f32::INFINITY
        } else {
            0.0
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1), // Titre
                Constraint::Length(1), // Stats
                Constraint::Length(1), // Objectif
                Constraint::Length(1), // Gauge
            ])
            .margin(1)
            .split(area);

        let prefix = if is_selected { "▶ " } else { "  " };
        let title_line = Line::from(vec![
            Span::styled(prefix, Style::default().fg(COLOR_PRIMARY)),
            Span::styled(&book.title, Style::default().add_modifier(Modifier::BOLD)),
        ]);
        f.render_widget(Paragraph::new(title_line), chunks[0]);

        let stats_line = Line::from(vec![
            Span::raw("   "),
            Span::styled(format!("{:.1}%", percent), Style::default().fg(COLOR_SUCCESS)),
            Span::styled("  •  ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("{} pages restantes", remaining_pages), Style::default().fg(COLOR_ACCENT)),
            Span::styled(format!(" / {}", book.total_pages), Style::default().fg(COLOR_TEXT_DIM)),
        ]);
        f.render_widget(Paragraph::new(stats_line), chunks[1]);

        let goal_text = if pages_per_day_needed.is_finite() && pages_per_day_needed > 0.0 {
            format!("Objectif: {:.1} p/jour ({} jours restants)", pages_per_day_needed, days_left)
        } else if remaining_pages > 0 {
            "Objectif: dépassé, lire plus vite!".to_string()
        } else {
            "Objectif: terminé!".to_string()
        };

        let goal_line = Line::from(vec![
            Span::raw("   "),
            Span::styled(goal_text, Style::default().fg(COLOR_GOAL).add_modifier(Modifier::ITALIC)),
        ]);
        f.render_widget(Paragraph::new(goal_line), chunks[2]);

        let gauge = Gauge::default()
            .gauge_style(Style::default().fg(COLOR_SUCCESS).bg(Color::Rgb(60, 60, 60)))
            .ratio(progress.min(1.0).max(0.0))
            .label(format!("{}/{} p.", current_page, book.total_pages))
            .use_unicode(true);
        f.render_widget(gauge, chunks[3]);
    }
}

fn draw_right_panel(f: &mut Frame, app: &App, area: Rect) {
    let tabs_titles = vec![" [f1] À LIRE ", " [f2] TERMINÉS "];
    let selected_tab = match app.right_panel_mode {
        RightPanelMode::ToRead => 0,
        RightPanelMode::Finished => 1,
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    let tabs = Tabs::new(tabs_titles)
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded))
        .select(selected_tab)
        .highlight_style(Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD))
        .divider("|");
    f.render_widget(tabs, chunks[0]);

    let books = match app.right_panel_mode {
        RightPanelMode::ToRead => app.state.get_to_read_books(),
        RightPanelMode::Finished => app.state.get_finished_books(),
    };

    let items: Vec<ListItem> = books.iter().enumerate().map(|(i, b)| {
        let is_selected = Some(i) == app.selected_to_read_index;
        let icon = if matches!(app.right_panel_mode, RightPanelMode::Finished) { "✔ " } else { "○ " };

        let style = if is_selected {
            Style::default().fg(COLOR_PRIMARY).bg(COLOR_BG_ACTIVE).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(COLOR_TEXT_DIM)
        };

        let title = if matches!(app.right_panel_mode, RightPanelMode::Finished) {
            format!("  {} {} ({} pages)", icon, b.title, b.total_pages)
        } else {
            format!("  {} {}", icon, b.title)
        };

        ListItem::new(title).style(style)
    }).collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::LEFT | Borders::RIGHT | Borders::BOTTOM).border_type(BorderType::Rounded));
    f.render_widget(list, chunks[1]);
}

fn draw_input_modal(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 40, f.size());
    f.render_widget(Clear, area);

    let block = Block::default()
        .title(" SAISIE ")
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(COLOR_ACCENT));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Length(3), Constraint::Min(0)])
        .margin(1)
        .split(inner);

    let label = match app.input_mode {
        InputMode::AddingBook => "Titre du nouveau livre :",
        InputMode::EditingPage => "Nouvelle page actuelle :",
        InputMode::EditingTotalPages => "Nombre total de pages :",
        InputMode::EditingGoalDays => "Objectif en jours pour finir le livre :",
        _ => "",
    };
    f.render_widget(Paragraph::new(label).style(Style::default().fg(COLOR_TEXT_DIM)), chunks[0]);

    let input = Paragraph::new(app.input_buffer.as_str())
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(COLOR_PRIMARY)));
    f.render_widget(input, chunks[1]);

    f.set_cursor(chunks[1].x + app.input_buffer.len() as u16 + 1, chunks[1].y + 1);
}

fn draw_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let mode_name = format!(" MODE: {:?} ", app.input_mode).to_uppercase();
    let status = Paragraph::new(Line::from(vec![
            Span::styled(mode_name, Style::default().bg(COLOR_PRIMARY).fg(Color::Black)),
            Span::raw(" | "),
            Span::styled(" q: Quitter | ?: Aide | o: Objectif ", Style::default().fg(COLOR_TEXT_DIM)),
    ])).style(Style::default().bg(Color::Rgb(30, 30, 30)));
    f.render_widget(status, area);
}

fn draw_quick_help_area(f: &mut Frame, _app: &App, area: Rect) {
    let help_text = " j/k: Naviguer | Tab: Switch Panneau | e: Éditer Page | t: Pages Total | o: Objectif | m: Terminer ";
    let p = Paragraph::new(help_text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded).border_style(Style::default().fg(Color::DarkGray)));
    f.render_widget(p, area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

fn draw_help_screen(f: &mut Frame) {
    let area = centered_rect(80, 80, f.size());
    f.render_widget(Clear, area);

    let block = Block::default()
        .title(" 💡 AIDE COMPLÈTE - RACCOURCIS ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(COLOR_ACCENT));

    let help_text = vec![
        Line::from(Span::styled("        NAVIGATION        ", Style::default().bg(COLOR_PRIMARY).fg(Color::Black))),
        Line::from("  j/k       : Sélectionner un livre (En cours)"),
        Line::from("  Tab       : Basculer vers le panneau droit"),
        Line::from("  f         : Changer d'onglet (À lire / Terminés)"),
        Line::from(""),
        Line::from(Span::styled("        ACTIONS           ", Style::default().bg(COLOR_PRIMARY).fg(Color::Black))),
        Line::from("  e / t     : Modifier Page Actuelle / Totale"),
        Line::from("  o         : Modifier l'objectif en jours"),
        Line::from("  m         : Marquer comme terminé"),
        Line::from("  a         : Ajouter un nouveau livre"),
        Line::from("  h         : Voir l'historique détaillé"),
        Line::from(""),
        Line::from(Span::styled("        ORGANISATION      ", Style::default().bg(COLOR_PRIMARY).fg(Color::Black))),
        Line::from("  J / K     : Déplacer le livre (Haut / Bas)"),
        Line::from("  H / L     : Déplacer tout en haut / tout en bas"),
        Line::from("  + / -     : Ajuster la taille de la tranche active"),
        Line::from(""),
        Line::from(Span::styled("        SYSTÈME           ", Style::default().bg(COLOR_ACCENT).fg(Color::Black))),
        Line::from("  s / l     : Sauvegarder / Charger (books.txt)"),
        Line::from("  !         : Voir les logs système"),
        Line::from("  ? / Esc   : Fermer l'aide"),
        Line::from("  q         : Quitter l'application"),
        ];

    let help_paragraph = Paragraph::new(help_text)
        .block(block)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: false });

    f.render_widget(help_paragraph, area);
}

fn draw_logs_screen(f: &mut Frame, app: &App) {
    let area = centered_rect(80, 60, f.size());
    f.render_widget(Clear, area);

    let block = Block::default()
        .title(" 📝 LOGS DE SESSION ")
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(COLOR_WARNING));

    let inner_area = block.inner(area);
    f.render_widget(block, area);

    let items: Vec<ListItem> = app.logs.iter().rev().map(|log| {
        ListItem::new(log.clone()).style(Style::default().fg(COLOR_TEXT_DIM))
    }).collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::NONE));

    f.render_widget(list, inner_area);
}

fn draw_history_screen(f: &mut Frame, app: &App) {
    let area = centered_rect(85, 85, f.size());
    f.render_widget(Clear, area);

    let book_title = app.viewing_history_for.as_deref().unwrap_or("Inconnu");
    let book = app.state.all_books.iter().find(|b| b.title == book_title);

    let main_block = Block::default()
        .title(format!(" 📜 HISTORIQUE : {} ", book_title.to_uppercase()))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(COLOR_PRIMARY));

    let inner_area = main_block.inner(area);
    f.render_widget(main_block, area);

    if let Some(book) = book {
        let stats = app.state.get_book_stats(&book.title);

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(12), // Stats et objectif
                Constraint::Min(5),    // Liste des sessions
                Constraint::Length(3), // Footer (Statut + Aide)
            ])
            .margin(1)
            .split(inner_area);

        // 1. STATISTIQUES ET OBJECTIF
        let mut stats_text = vec![
            Line::from(vec![
                Span::styled(" 📊 RÉSUMÉ DE LECTURE ", Style::default().fg(COLOR_ACCENT).add_modifier(Modifier::BOLD)),
            ]),
        ];

        if let Some(s) = stats {
            stats_text.extend(vec![
                Line::from(format!(" • Pages lues au total : {} pages", s.total_pages_read)),
                Line::from(format!(" • Moyenne par jour    : {:.1} pages/jour", s.pages_per_day)),
            ]);

            if let Some(last_date) = s.last_read_date {
                stats_text.push(Line::from(format!(" • Dernière lecture   : {}", last_date.format("%d/%m/%Y"))));
            }

            stats_text.push(Line::from(""));

            if let Some(goal_info) = &s.remaining_days {
                stats_text.push(Line::from(vec![
                    Span::styled(" 🎯 OBJECTIF DE LECTURE ", Style::default().fg(COLOR_GOAL).add_modifier(Modifier::BOLD)),
                ]));

                stats_text.push(Line::from(vec![
                    Span::raw(" • Objectif initial     : "),
                    Span::styled(format!("{} jours", goal_info.goal_days), Style::default().fg(COLOR_PRIMARY)),
                ]));

                stats_text.push(Line::from(vec![
                    Span::raw(" • Jours de lecture     : "),
                    Span::styled(format!("{} jours", goal_info.days_with_reading), Style::default().fg(COLOR_SUCCESS)),
                ]));

                let days_left_display = if goal_info.days_left > 0 {
                    format!("{} jours", goal_info.days_left)
                } else {
                    "Objectif atteint!".to_string()
                };

                stats_text.push(Line::from(vec![
                    Span::raw(" • Jours restants (objectif) : "),
                    Span::styled(days_left_display,
                        if goal_info.days_left == 0 { Style::default().fg(COLOR_SUCCESS) }
                        else if goal_info.days_left <= 3 { Style::default().fg(Color::Red) }
                        else if goal_info.days_left <= 5 { Style::default().fg(COLOR_WARNING) }
                        else { Style::default().fg(COLOR_PRIMARY) }.add_modifier(Modifier::BOLD)),
                ]));

                if goal_info.days_left > 0 && goal_info.remaining_pages > 0 {
                    let pages_per_day_needed = goal_info.remaining_pages as f32 / goal_info.days_left as f32;
                    let pages_needed_display = if pages_per_day_needed > 0.0 {
                        format!("{:.1} pages/jour", pages_per_day_needed)
                    } else {
                        "0 pages/jour".to_string()
                    };

                    stats_text.push(Line::from(vec![
                        Span::raw(" • À lire par jour      : "),
                        Span::styled(pages_needed_display,
                            if pages_per_day_needed > 50.0 { Style::default().fg(Color::Red) }
                            else if pages_per_day_needed > 30.0 { Style::default().fg(COLOR_WARNING) }
                            else { Style::default().fg(COLOR_SUCCESS) }.add_modifier(Modifier::BOLD)),
                    ]));
                } else if goal_info.remaining_pages > 0 {
                    stats_text.push(Line::from(vec![
                        Span::styled(" ⚠  Objectif dépassé, lisez plus vite !",
                            Style::default().fg(Color::Red)),
                    ]));
                } else if goal_info.remaining_pages == 0 {
                    stats_text.push(Line::from(vec![
                        Span::styled(" ✅ Livre terminé! Objectif atteint!", Style::default().fg(COLOR_SUCCESS)),
                    ]));
                }
            } else if let BookStatus::Finished { .. } = book.status {
                stats_text.push(Line::from(vec![
                    Span::styled(" ✅ LIVRE TERMINÉ ", Style::default().fg(COLOR_SUCCESS).add_modifier(Modifier::BOLD)),
                ]));

                stats_text.push(Line::from(vec![
                    Span::raw(" • Objectif initial       : "),
                    Span::styled(format!("{} jours", s.goal_days), Style::default().fg(COLOR_TEXT_DIM)),
                ]));
            }
        }

        let stats_paragraph = Paragraph::new(stats_text)
            .block(Block::default().borders(Borders::BOTTOM).border_style(Style::default().fg(Color::DarkGray)));
        f.render_widget(stats_paragraph, chunks[0]);

        // 2. LISTE DES SESSIONS
        let history_items: Vec<ListItem> = book.reading_history.iter().rev().take(15).map(|session| {
            let date = session.date.format("%d/%m %H:%M").to_string();
            let note = if let Some(n) = &session.note { format!(" | Note: {}", n) } else { "".to_string() };

            ListItem::new(Line::from(vec![
                Span::styled(format!(" {} ", date), Style::default().bg(Color::Rgb(60, 60, 60))),
                Span::raw(format!(" +{} p. ", session.pages_read)),
                Span::styled(format!("({} ➔ {})", session.from_page, session.to_page), Style::default().fg(COLOR_TEXT_DIM)),
                Span::styled(note, Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::ITALIC)),
            ]))
        }).collect();

        let history_list = List::new(history_items)
            .block(Block::default().title(" 📅 DERNIÈRES SESSIONS ").borders(Borders::NONE));
        f.render_widget(history_list, chunks[1]);

        // 3. FOOTER
        let footer_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(1), Constraint::Length(1)])
            .split(chunks[2]);

        let status_msg = match &book.status {
            BookStatus::Finished { finished_at } => format!("✅ Terminé le {}", finished_at.format("%d/%m/%Y")),
            BookStatus::InProgress { current_page, .. } => {
                let perc = (*current_page as f64 / book.total_pages as f64) * 100.0;
                format!("📖 En cours : {:.1}% ({} / {} pages)", perc, current_page, book.total_pages)
            }
            BookStatus::ToRead => "⏳ Dans la liste d'attente".to_string(),
        };

        f.render_widget(Paragraph::new(status_msg).alignment(Alignment::Center).style(Style::default().fg(COLOR_SUCCESS)), footer_layout[0]);

        f.render_widget(
            Paragraph::new("Appuyez sur 'c' pour fusionner les sessions du même jour | 'o' pour modifier l'objectif")
                .alignment(Alignment::Center)
                .style(Style::default().fg(Color::DarkGray).add_modifier(Modifier::ITALIC)),
            footer_layout[1]
        );
    }
}

fn draw_dashboard_screen(f: &mut Frame, app: &App) {
    let area = centered_rect(70, 60, f.size());
    f.render_widget(Clear, area);

    let stats = app.state.get_global_stats();

    let block = Block::default()
        .title(" 📊 TABLEAU DE BORD GLOBAL ")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(COLOR_PRIMARY));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Titre / Période
            Constraint::Length(4), // Pages lues
            Constraint::Length(4), // Vitesse et Temps
            Constraint::Min(0),    // Légende
        ])
        .margin(1)
        .split(inner);

    let pages_text = vec![
        Line::from(vec![
            Span::styled("Ce mois : ", Style::default().fg(COLOR_TEXT_DIM)),
            Span::styled(format!("{} pages", stats.pages_this_month), Style::default().fg(COLOR_SUCCESS).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled("Cette année : ", Style::default().fg(COLOR_TEXT_DIM)),
            Span::styled(format!("{} pages", stats.pages_this_year), Style::default().fg(COLOR_PRIMARY).add_modifier(Modifier::BOLD)),
        ]),
    ];
    f.render_widget(Paragraph::new(pages_text).block(Block::default().title(" 📖 LECTURE ")), chunks[1]);

    let speed_val = if stats.global_average_speed > 0.0 {
        format!("{:.2} pages/min", stats.global_average_speed)
    } else {
        "N/A (Temps non saisi)".to_string()
    };

    let perf_text = vec![
        Line::from(vec![
            Span::styled("Vitesse globale : ", Style::default().fg(COLOR_TEXT_DIM)),
            Span::styled(speed_val, Style::default().fg(COLOR_ACCENT)),
        ]),
        Line::from(vec![
            Span::styled("Objectif restant : ", Style::default().fg(COLOR_TEXT_DIM)),
            Span::styled(format!("{} pages", stats.total_remaining_pages), Style::default().fg(Color::White)),
        ]),
    ];
    f.render_widget(Paragraph::new(perf_text).block(Block::default().title(" ⚡ ESTIMATIONS ")), chunks[2]);
}
