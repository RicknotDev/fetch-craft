mod app;
mod colors;
mod config;
mod logos;
mod preview;
mod presets;
mod modules;
mod theme;
mod ui;

use app::{App, Mode, Panel};
use crossterm::event::{self, Event, KeyCode};
use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use std::io;
use std::time::{Duration, Instant};

fn main() -> anyhow::Result<()> {
    // Check fastfetch early
    if !crate::preview::check_fastfetch_installed() {
        eprintln!("⚠️  fastfetch no está instalado o no está en PATH.");
        eprintln!("   El preview en vivo no estará disponible.");
        eprintln!("   Instala fastfetch desde https://github.com/fastfetch-cli/fastfetch");
    }

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new()?;
    // Initial preview
    app.update_preview();

    let tick_rate = Duration::from_millis(200);
    let mut last_tick = Instant::now();
    let mut last_preview_update = Instant::now();
    let preview_debounce = Duration::from_millis(200);
    let mut needs_preview_update = false;

    loop {
        // Check exit flag
        if app.exiting {
            break;
        }

        // Check exit confirmation dialog
        if app.mode == Mode::ExitConfirm {
            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    match key.code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => {
                            app.confirm_exit();
                            app.exiting = true;
                        }
                        KeyCode::Char('n') | KeyCode::Char('N') => {
                            app.cancel_exit();
                        }
                        KeyCode::Char('s') | KeyCode::Char('S') => {
                            let _ = app.save();
                            app.exiting = true;
                        }
                        KeyCode::Esc => {
                            app.cancel_exit();
                        }
                        _ => {}
                    }
                }
            }
            terminal.draw(|f| ui::draw(f, &app))?;
            continue;
        }

        // Normal event handling
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match app.mode {
                    Mode::ColorPicker => handle_color_picker_key(&mut app, key),
                    Mode::PresetSave => handle_preset_save_key(&mut app, key),
                    Mode::LogoPathInput => handle_path_input_key(&mut app, key),
                    Mode::PresetExportPath => handle_preset_export_key(&mut app, key),
                    Mode::PresetImportPath => handle_preset_import_key(&mut app, key),
                    Mode::LogoTypeSelect => handle_logo_type_key(&mut app, key),
                    Mode::LogoAsciiPreview => handle_logo_ascii_preview_key(&mut app, key),
                    Mode::LogoWebSearch => handle_logo_search_key(&mut app, key),
                    Mode::PresetDiff => handle_preset_diff_key(&mut app, key),
                    Mode::Normal => handle_normal_key(&mut app, key),
                    Mode::ExitConfirm => {}
                }
            }
        }

        // Periodic render
        if last_tick.elapsed() >= tick_rate {
            terminal.draw(|f| ui::draw(f, &app))?;
            last_tick = Instant::now();

            if app.dirty && last_preview_update.elapsed() >= preview_debounce {
                needs_preview_update = true;
            }
        }

        // Debounced preview update
        if needs_preview_update {
            app.update_preview();
            last_preview_update = Instant::now();
            needs_preview_update = false;
        }
    }

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    Ok(())
}

fn handle_normal_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        // Navigation
        KeyCode::Tab => app.next_panel(),
        KeyCode::BackTab => app.previous_panel(),

        // Quit
        KeyCode::Char('q') | KeyCode::Esc => app.request_exit(),

        // Force quit (capital Q, skips dirty check)
        KeyCode::Char('Q') => app.exiting = true,

        // Save
        KeyCode::Char('s') if app.panel == Panel::Presets => app.open_preset_save(),
        KeyCode::Char('s') => {
            let _ = app.save();
        }

        // Navigation for all panels (j/k = down/up)
        KeyCode::Char('j') => match app.panel {
            Panel::Modules => app.module_next(),
            Panel::Appearance => app.appearance_next(),
            Panel::Presets => app.preset_panel.next(app.preset_store.presets.len().max(1)),
            _ => {}
        },
        KeyCode::Char('k') => match app.panel {
            Panel::Modules => app.module_prev(),
            Panel::Appearance => app.appearance_prev(),
            Panel::Presets => app.preset_panel.previous(),
            _ => {}
        },
        KeyCode::Char('u') | KeyCode::Char('K') => app.module_move_up(),
        KeyCode::Char('d') | KeyCode::Char('J') => app.module_move_down(),
        KeyCode::Char(' ') => app.module_toggle(),
        KeyCode::Char('a') if app.panel == Panel::Modules => app.module_toggle_all(),
        KeyCode::Char('a') => {}

        // Appearance controls
        KeyCode::Char('h') | KeyCode::Left if app.panel == Panel::Appearance => app.appearance_decrement(),
        KeyCode::Char('h') | KeyCode::Left => {}
        KeyCode::Char('l') | KeyCode::Right if app.panel == Panel::Appearance => app.appearance_increment(),
        KeyCode::Char('l') | KeyCode::Right => {}

        // Preset load with diff (L key, not 'l')
        KeyCode::Char('L')
            if app.panel == Panel::Presets
                && !app.preset_store.presets.is_empty()
                && app.preset_panel.selected < app.preset_store.presets.len() =>
        {
            app.preset_show_diff(app.preset_panel.selected);
        }
        KeyCode::Char('L') => {}

        // Module color editing (when in modules panel)
        KeyCode::Char('c') if app.panel == Panel::Modules => app.edit_selected_module_key_color(),
        KeyCode::Char('c') => {}
        KeyCode::Char('v') if app.panel == Panel::Modules => app.edit_selected_module_value_color(),
        KeyCode::Char('v') => {}

        // Switch to presets panel
        KeyCode::Char('p') => app.panel = Panel::Presets,

        // Toggle alignment for selected module
        KeyCode::Char('A') if app.panel == Panel::Modules => app.edit_selected_module_alignment(),
        KeyCode::Char('A') => {}

        // Preset controls
        KeyCode::Char('r') if app.panel == Panel::Presets => app.preset_random(),
        KeyCode::Char('r') => {}
        KeyCode::Enter
            if app.panel == Panel::Presets
                && !app.preset_store.presets.is_empty()
                && app.preset_panel.selected < app.preset_store.presets.len() =>
        {
            app.preset_show_diff(app.preset_panel.selected);
        }
        KeyCode::Enter => {}
        KeyCode::Char('E') if app.panel == Panel::Presets => app.open_preset_export(),
        KeyCode::Char('E') => {}
        KeyCode::Char('I') if app.panel == Panel::Presets => app.open_preset_import(),
        KeyCode::Char('I') => {}
        KeyCode::Char('D')
            if app.panel == Panel::Presets && !app.preset_store.presets.is_empty() =>
        {
            app.preset_delete(app.preset_panel.selected);
        }
        KeyCode::Char('D') => {}

        // Preview navigation
        KeyCode::Up => match app.panel {
            Panel::Modules => app.module_prev(),
            Panel::Appearance => app.appearance_prev(),
            Panel::Presets => app.preset_panel.previous(),
            _ => {}
        },
        KeyCode::Down => match app.panel {
            Panel::Modules => app.module_next(),
            Panel::Appearance => app.appearance_next(),
            Panel::Presets => app.preset_panel.next(app.preset_store.presets.len().max(1)),
            _ => {}
        },

        _ => {}
    }
}

fn handle_color_picker_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => app.color_picker_move(0, -1),
        KeyCode::Down | KeyCode::Char('j') => app.color_picker_move(0, 1),
        KeyCode::Left | KeyCode::Char('h') => app.color_picker_move(-1, 0),
        KeyCode::Right | KeyCode::Char('l') => app.color_picker_move(1, 0),
        KeyCode::Enter => app.color_picker_confirm(),
        KeyCode::Esc => app.color_picker_cancel(),
        _ => {}
    }
}

fn handle_path_input_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        KeyCode::Enter => app.logo_path_input_confirm(),
        KeyCode::Esc => app.logo_path_input_cancel(),
        KeyCode::Backspace => app.path_input_backspace(),
        KeyCode::Tab => app.logo_open_search(),
        KeyCode::Char(c) if is_path_char(c) => app.path_input_char(c),
        _ => {}
    }
}

fn handle_preset_export_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        KeyCode::Enter => app.preset_export_confirm(),
        KeyCode::Esc => app.preset_export_cancel(),
        KeyCode::Backspace => app.path_input_backspace(),
        KeyCode::Char(c) if is_path_char(c) => app.path_input_char(c),
        _ => {}
    }
}

fn handle_preset_import_key(app: &mut App, key: event::KeyEvent) {
    if app.preset_import_name_editing {
        match key.code {
            KeyCode::Enter => app.preset_import_name_confirm(),
            KeyCode::Esc => app.preset_import_cancel(),
            KeyCode::Backspace => app.preset_import_name_backspace(),
            KeyCode::Char(c) if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' => app.preset_import_name_char(c),
            _ => {}
        }
    } else {
        match key.code {
            KeyCode::Enter => app.preset_import_path_confirm(),
            KeyCode::Esc => app.preset_import_cancel(),
            KeyCode::Backspace => app.path_input_backspace(),
            KeyCode::Char(c) if is_path_char(c) => app.path_input_char(c),
            _ => {}
        }
    }
}

fn is_path_char(c: char) -> bool {
    c.is_alphanumeric() || c == '/' || c == '\\' || c == '.' || c == '~'
        || c == '-' || c == '_' || c == ' ' || c == ':'
}

fn handle_preset_save_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        KeyCode::Enter => app.preset_save(),
        KeyCode::Esc => app.preset_cancel_save(),
        KeyCode::Backspace => app.preset_save_backspace(),
        KeyCode::Char(c) if c.is_alphanumeric() || c == '-' || c == '_' || c == ' ' => app.preset_save_char(c),
        _ => {}
    }
}

fn handle_logo_type_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        KeyCode::Up | KeyCode::Char('k') => app.logo_type_prev(),
        KeyCode::Down | KeyCode::Char('j') => app.logo_type_next(),
        KeyCode::Enter => app.logo_type_confirm(),
        KeyCode::Esc => app.logo_type_cancel(),
        _ => {}
    }
}

fn handle_logo_ascii_preview_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => app.logo_ascii_preview_confirm(),
        KeyCode::Char('n') | KeyCode::Char('N') => app.logo_ascii_preview_cancel(),
        KeyCode::Char('s') | KeyCode::Char('S') => app.logo_open_search(),
        KeyCode::Esc => {
            app.logo_ascii_validation = None;
            app.mode = Mode::Normal;
        }
        _ => {}
    }
}

fn handle_logo_search_key(app: &mut App, key: event::KeyEvent) {
    if app.logo_search_query.is_empty() && app.logo_search_results.is_empty() {
        // Input mode for search query
        match key.code {
            KeyCode::Enter => app.logo_search_execute(),
            KeyCode::Esc => app.logo_search_cancel(),
            KeyCode::Backspace => app.logo_search_backspace(),
            KeyCode::Char(c) => app.logo_search_char(c),
            _ => {}
        }
    } else if !app.logo_search_results.is_empty() {
        // Results navigation mode
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => app.logo_search_prev(),
            KeyCode::Down | KeyCode::Char('j') => app.logo_search_next(),
            KeyCode::Enter => app.logo_search_download(),
            KeyCode::Esc => app.logo_search_cancel(),
            _ => {}
        }
    } else {
        // Error state
        match key.code {
            KeyCode::Enter => app.logo_search_execute(),
            KeyCode::Esc => app.logo_search_cancel(),
            _ => {}
        }
    }
}

fn handle_preset_diff_key(app: &mut App, key: event::KeyEvent) {
    match key.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => app.preset_diff_confirm(),
        KeyCode::Char('n') | KeyCode::Char('N') => app.preset_diff_cancel(),
        KeyCode::Esc => app.preset_diff_cancel(),
        _ => {}
    }
}
