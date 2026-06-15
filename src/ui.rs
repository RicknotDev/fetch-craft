use crate::app::{App, Mode, Panel};
use crate::colors::{color_index_to_hex, index_to_color_name};
use crate::theme::Theme;
use ansi_to_tui::IntoText;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

// ── Public draw entry point ──────────────────────────────────────────────

pub fn draw(f: &mut Frame, app: &App) {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(f.size());

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(2, 5), Constraint::Ratio(3, 5)])
        .split(vertical[0]);

    draw_status_bar(f, app, vertical[1]);

    match app.mode {
        Mode::ColorPicker
        | Mode::ExitConfirm
        | Mode::PresetSave
        | Mode::LogoTypeSelect
        | Mode::LogoAsciiPreview
        | Mode::LogoWebSearch
        | Mode::PresetDiff
        | Mode::LogoPathInput
        | Mode::PresetExportPath
        | Mode::PresetImportPath => {
            draw_left_panel(f, app, chunks[0]);
            draw_preview(f, app, chunks[1]);
            draw_overlay(f, app);
        }
        Mode::Normal => {
            draw_left_panel(f, app, chunks[0]);
            draw_preview(f, app, chunks[1]);
        }
    }
}

// ── Status bar (bottom) ──────────────────────────────────────────────────

fn draw_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let (help, is_dirty) = match app.mode {
        Mode::Normal => match app.panel {
            Panel::Modules => (
                " Tab:panel  ↑/k:subir  ↓/j:bajar  Space:toggle  u/d:reordenar  a:todo  c/v:color  A:align  s:guardar  q:salir",
                app.dirty,
            ),
            Panel::Appearance => (
                " Tab:panel  ↑/k:campo ant  ↓/j:campo sig  ←/h:decrementar  →/l:incrementar  s:guardar  q:salir",
                app.dirty,
            ),
            Panel::Presets => (
                " Tab:panel  ↑/k:subir  ↓/j:bajar  Enter/L:cargar  s:guardar  D:eliminar  R:random  E:export  I:import  q:salir",
                app.dirty,
            ),
            Panel::Preview => (" Tab:panel  q:salir", app.dirty),
        },
        Mode::ColorPicker => (" ↑/↓/←/→:mover  Enter:confirmar  Esc:cancelar", false),
        Mode::ExitConfirm => (" Y:salir sin guardar  S:guardar y salir  N/Esc:cancelar", false),
        Mode::PresetSave => (" Escribir nombre  Enter:guardar  Esc:cancelar", false),
        Mode::LogoTypeSelect => (" ↑/↓:seleccionar  Enter:continuar  Esc:cancelar", false),
        Mode::LogoAsciiPreview => {
            (" Y:aplicar  N:otro archivo  S:buscar online  Esc:cancelar", false)
        }
        Mode::LogoWebSearch => {
            if app.logo_search_query.is_empty() && app.logo_search_results.is_empty() {
                (" Escribir búsqueda  Enter:buscar  Esc:cancelar", false)
            } else if app.logo_downloading {
                (" Descargando…", false)
            } else if !app.logo_search_results.is_empty() {
                (" ↑/↓:navegar  Enter:descargar  Esc:volver", false)
            } else {
                (" Enter:buscar  Esc:cancelar", false)
            }
        }
        Mode::PresetDiff => (" Y:aplicar preset  N/Esc:cancelar", false),
        Mode::LogoPathInput => {
            (" Escribir ruta  Enter:confirmar  Tab:buscar online  Esc:cancelar", false)
        }
        Mode::PresetExportPath => (" Escribir ruta  Enter:exportar  Esc:cancelar", false),
        Mode::PresetImportPath => {
            if app.preset_import_name_editing {
                (" Escribir nombre  Enter:importar  Esc:cancelar", false)
            } else {
                (" Escribir ruta del archivo  Enter:continuar  Esc:cancelar", false)
            }
        }
    };

    let bar_style = if is_dirty {
        Theme::instance().status_bar_dirty
    } else {
        Theme::instance().status_bar
    };

    // Left: help text on colored bar
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(help, bar_style))),
        area,
    );

    // Right: dirty pill
    if is_dirty {
        let pill = " ● NO GUARDADO ";
        let w = pill.chars().count() as u16;
        let rect = Rect::new(area.x + area.width.saturating_sub(w), area.y, w, 1);
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(pill, Theme::instance().status_dirty_text))),
            rect,
        );
    }
}

// ── Left panel (modules + appearance + presets) ──────────────────────────

fn draw_left_panel(f: &mut Frame, app: &App, area: Rect) {
    let vert = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Ratio(2, 5),
            Constraint::Ratio(1, 5),
            Constraint::Ratio(2, 5),
        ])
        .split(area);

    draw_modules(f, app, vert[0]);
    draw_appearance(f, app, vert[1]);
    draw_presets(f, app, vert[2]);
}

fn panel_block(title: &str, focused: bool) -> Block<'static> {
    let (border, title_style, arrow) = if focused {
        (
            Theme::instance().border_focused,
            Theme::instance().title,
            " ◀",
        )
    } else {
        (
            Theme::instance().border,
            Theme::instance().title_inactive,
            "",
        )
    };

    Block::default()
        .title(Line::from(Span::styled(
            format!(" {}{}", title, arrow),
            title_style,
        )))
        .borders(Borders::ALL)
        .border_style(border)
}

fn scroll_indicator(items_len: usize, selected: usize, visible_max: usize) -> &'static str {
    if items_len <= visible_max {
        ""
    } else if selected == 0 {
        " ▼"
    } else if selected >= items_len.saturating_sub(1) {
        " ▲"
    } else {
        " ▲▼"
    }
}

// ── Modules list ─────────────────────────────────────────────────────────

fn draw_modules(f: &mut Frame, app: &App, area: Rect) {
    let focused = app.panel == Panel::Modules;
    let enabled_count = app.modules.items.iter().filter(|m| m.enabled).count();
    let title = format!("MÓDULOS  {}/{}", enabled_count, app.modules.items.len());

    let block = panel_block(&title, focused);
    let inner = block.inner(area);

    let total = app.modules.items.len();
    let visible = inner.height.max(1) as usize;

    // Scroll offset: keep the selected item visible
    let offset = if total <= visible {
        0
    } else if app.modules.selected + 1 > visible {
        // Scroll down so the selected item is at the bottom of the visible area
        (app.modules.selected + 1).saturating_sub(visible)
    } else {
        0
    };

    let items: Vec<ListItem> = app
        .modules
        .items
        .iter()
        .enumerate()
        .skip(offset)
        .take(visible)
        .map(|(i, m)| {
            let check = if m.enabled { "[✓]" } else { "[ ]" };
            let item_style = if i == app.modules.selected && focused {
                Theme::instance().selection
            } else if i == app.modules.selected {
                Theme::instance().selection_inactive
            } else if m.enabled {
                Theme::instance().text
            } else {
                Theme::instance().text_disabled
            };

            let mut spans: Vec<Span> = vec![
                Span::styled(check, item_style),
                Span::styled(format!(" {}", m.name), item_style),
            ];

            // Color swatches: show the actual colors for modules with custom color overrides
            if !m.color_key.is_empty() || !m.color_value.is_empty() {
                spans.push(Span::raw(" "));
                if !m.color_key.is_empty() {
                    let idx = crate::colors::color_name_to_index(&m.color_key);
                    let fg = pick_contrast_fg(idx);
                    spans.push(Span::styled("██", Style::default().bg(Color::Indexed(idx)).fg(fg)));
                }
                if !m.color_value.is_empty() {
                    let idx = crate::colors::color_name_to_index(&m.color_value);
                    let fg = pick_contrast_fg(idx);
                    spans.push(Span::styled("██", Style::default().bg(Color::Indexed(idx)).fg(fg)));
                }
            }

            ListItem::new(Line::from(spans)).style(item_style)
        })
        .collect();

    f.render_widget(List::new(items).block(block), area);

    // Scroll indicator overlay (on top of list)
    let scroll = scroll_indicator(total, app.modules.selected, visible);
    if !scroll.is_empty() {
        let sx = inner.x + inner.width.saturating_sub(4);
        let sy = inner.y + inner.height.saturating_sub(1);
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(scroll, Theme::instance().text_muted))),
            Rect::new(sx, sy, 4, 1),
        );
    }
}

// ── Appearance panel ─────────────────────────────────────────────────────

fn draw_appearance(f: &mut Frame, app: &App, area: Rect) {
    let focused = app.panel == Panel::Appearance;
    let block = panel_block("APARIENCIA", focused);

    // Build color swatches for key and val colors
    let key_idx = crate::colors::color_name_to_index(&app.config.global_key_color);
    let val_idx = crate::colors::color_name_to_index(&app.config.global_value_color);
    let key_swatch = Span::styled("██", Style::default().bg(Color::Indexed(key_idx)).fg(pick_contrast_fg(key_idx)));
    let val_swatch = Span::styled("██", Style::default().bg(Color::Indexed(val_idx)).fg(pick_contrast_fg(val_idx)));

    let fields: Vec<Line> = vec![
        Line::from(Span::styled(
            format!("Logo     {}", app.config.logo_source),
            Style::default(),
        )),
        Line::from(Span::styled(
            format!("Sep      \"{}\"", app.config.separator),
            Style::default(),
        )),
        Line::from(Span::styled(
            format!("Pad L/R  {} / {}", app.config.padding_left, app.config.padding_right),
            Style::default(),
        )),
        Line::from(vec![
            Span::raw("Key col  "),
            key_swatch,
            Span::raw(format!(" {}", app.config.global_key_color)),
        ]),
        Line::from(vec![
            Span::raw("Val col  "),
            val_swatch,
            Span::raw(format!(" {}", app.config.global_value_color)),
        ]),
        Line::from(Span::styled(
            format!("Align    {:?}", app.modules.items[app.modules.selected].alignment),
            Style::default(),
        )),
    ];

    let items: Vec<ListItem> = fields
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            let style = if i == app.appearance_selected && focused {
                Theme::instance().selection
            } else if i == app.appearance_selected {
                Theme::instance().selection_inactive
            } else {
                Theme::instance().text
            };
            ListItem::new(line).style(style)
        })
        .collect();

    f.render_widget(List::new(items).block(block), area);
}

// ── Presets list ─────────────────────────────────────────────────────────

fn draw_presets(f: &mut Frame, app: &App, area: Rect) {
    let focused = app.panel == Panel::Presets;
    let block = panel_block("PRESETS", focused);
    let inner = block.inner(area);
    let total = app.preset_store.presets.len();

    let has_message = app.preset_panel.message.is_some();
    let msg_lines = if has_message { 2 } else { 0 };
    let visible = inner.height.max(1) as usize;
    let max_items = visible.saturating_sub(msg_lines + 1);

    // Scroll offset: keep the selected preset visible
    let offset = if total <= max_items {
        0
    } else if app.preset_panel.selected + 1 > max_items {
        (app.preset_panel.selected + 1).saturating_sub(max_items)
    } else {
        0
    };

    let mut lines: Vec<Line> = Vec::new();
    for (i, p) in app.preset_store.presets.iter().enumerate().skip(offset).take(max_items) {
        let style = if i == app.preset_panel.selected && focused {
            Theme::instance().selection
        } else if i == app.preset_panel.selected {
            Theme::instance().selection_inactive
        } else {
            Theme::instance().text
        };
        lines.push(Line::from(Span::styled(format!(" {}", p.name), style)));
    }

    // Show ellipsis if there are more items below
    if offset + max_items < total {
        lines.push(Line::from(Span::styled(" …", Theme::instance().text_muted)));
    }

    let paragraph = Paragraph::new(lines).block(block);
    f.render_widget(paragraph, area);

    // Message overlay at bottom
    if let Some(ref msg) = app.preset_panel.message {
        let msg_area = Rect::new(
            area.x + 1,
            area.y + area.height.saturating_sub(2),
            area.width.saturating_sub(2),
            1,
        );
        f.render_widget(
            Paragraph::new(Line::from(Span::styled(msg.clone(), Theme::instance().success))),
            msg_area,
        );
    }
}

// ── Preview panel (right side) ───────────────────────────────────────────

fn draw_preview(f: &mut Frame, app: &App, area: Rect) {
    let focused = app.panel == Panel::Preview;
    // ── Error state ────────────────────────────────────────────────────
    if let Some(ref err) = app.preview_error {
        let lines = vec![
            Line::from(Span::raw("")),
            Line::from(Span::styled(
                " ⚠ Error en preview",
                Theme::instance().preview_error,
            )),
            Line::from(Span::raw("")),
            Line::from(Span::styled(
                format!("   {}", err),
                Theme::instance().error,
            )),
            Line::from(Span::raw("")),
            Line::from(Span::styled(
                "   → Verificar configuración y fastfetch",
                Theme::instance().text_muted,
            )),
        ];
        let widget = Paragraph::new(lines).block(panel_block("PREVIEW", focused));
        f.render_widget(widget, area);
        return;
    }

    // ── Empty placeholder ──────────────────────────────────────────────
    if app.preview_output.is_empty() {
        let lines = vec![
            Line::from(Span::raw("")),
            Line::from(Span::styled(
                "   Sin preview disponible",
                Theme::instance().text_disabled,
            )),
            Line::from(Span::raw("")),
            Line::from(Span::styled(
                "   • Instalar fastfetch >= 2.0",
                Theme::instance().text_muted,
            )),
            Line::from(Span::styled(
                "   • Habilitar módulos con Space",
                Theme::instance().text_muted,
            )),
            Line::from(Span::styled(
                "   • Guardar con s para aplicar cambios",
                Theme::instance().text_muted,
            )),
        ];
        let widget = Paragraph::new(lines).block(panel_block("PREVIEW", focused));
        f.render_widget(widget, area);
        return;
    }

    // ── Normal content with ANSI color parsing ────────────────────────
    // fastfetch --pipe outputs ANSI escape sequences. Parse them into
    // styled ratatui Spans so module colors and logo render correctly.
    let text = match app.preview_output.as_bytes().into_text() {
        Ok(t) => t,
        Err(_) => {
            // Fallback: plain text if ANSI parsing fails
            let lines: Vec<Line> = app
                .preview_output
                .lines()
                .map(|line| Line::from(Span::styled(line.to_string(), Theme::instance().preview_text)))
                .collect();
            let widget = Paragraph::new(lines)
                .block(panel_block("PREVIEW", focused))
                .wrap(Wrap { trim: false });
            f.render_widget(widget, area);
            return;
        }
    };

    let widget = Paragraph::new(text)
        .block(panel_block("PREVIEW", focused))
        .wrap(Wrap { trim: false });
    f.render_widget(widget, area);
}

// ── Overlay dispatcher ───────────────────────────────────────────────────

fn draw_overlay(f: &mut Frame, app: &App) {
    match app.mode {
        Mode::ColorPicker => draw_color_picker(f, app),
        Mode::ExitConfirm => draw_exit_confirm(f),
        Mode::PresetSave => draw_preset_save_dialog(f, app),
        Mode::LogoTypeSelect => draw_logo_type_dialog(f, app),
        Mode::LogoAsciiPreview => draw_logo_ascii_preview(f, app),
        Mode::LogoWebSearch => draw_logo_search_dialog(f, app),
        Mode::PresetDiff => draw_preset_diff_dialog(f, app),
        Mode::LogoPathInput => draw_logo_path_dialog(f, app),
        Mode::PresetExportPath => draw_preset_export_dialog(f, app),
        Mode::PresetImportPath => draw_preset_import_dialog(f, app),
        _ => {}
    }
}

// ── Helpers ──────────────────────────────────────────────────────────────

fn centered_rect(pct_x: u16, pct_y: u16, r: Rect) -> Rect {
    let v = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - pct_y) / 2),
            Constraint::Percentage(pct_y),
            Constraint::Percentage((100 - pct_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - pct_x) / 2),
            Constraint::Percentage(pct_x),
            Constraint::Percentage((100 - pct_x) / 2),
        ])
        .split(v[1])[1]
}

fn dialog_block(title: &str) -> Block<'static> {
    Block::default()
        .title(Line::from(Span::styled(
            format!(" {} ", title),
            Theme::instance().dialog_title,
        )))
        .borders(Borders::ALL)
        .border_style(Theme::instance().dialog_border)
}

// ── Color picker ─────────────────────────────────────────────────────────

fn draw_color_picker(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 70, f.size());
    let block = dialog_block("COLOR PICKER");
    let inner = block.inner(area);
    let cursor = app.color_picker.selected_index;

    let target_label = match app.color_picker.target.as_str() {
        "global_key" => "Color global de keys",
        "global_val" => "Color global de values",
        "module_key" => "Color del módulo (key)",
        "module_val" => "Color del módulo (value)",
        _ => &app.color_picker.target,
    };

    let mut rows: Vec<Line> = vec![
        Line::from(Span::styled(
            format!(" {}  ←/↑/↓/→ mover  Enter:confirmar  Esc:cancelar", target_label),
            Theme::instance().picker_label,
        )),
        Line::from(Span::raw("")),
    ];

    for row in 0..16 {
        let mut spans = vec![];

        for col in 0..16 {
            // Section labels on the left edge of each row
            if col == 0 {
                let label = match row {
                    0 => "SYS ",
                    1..=13 => "",
                    14..=15 => "GRAY",
                    _ => "",
                };
                spans.push(Span::styled(label, Theme::instance().picker_label));
                spans.push(Span::raw(" "));
            }
            let idx = (row * 16 + col) as u8;
            let bg = Color::Indexed(idx);

            let fg = pick_contrast_fg(idx);

            if idx == cursor {
                spans.push(Span::styled(
                    "><",
                    Style::default()
                        .bg(bg)
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ));
            } else {
                spans.push(Span::styled("  ", Style::default().bg(bg).fg(fg)));
            }
        }
        rows.push(Line::from(spans));
    }

    // ── Large color preview swatch ─────────────────────────────────────
    let hex = color_index_to_hex(cursor);
    let color_name = index_to_color_name(cursor);
    let preview_fg = pick_contrast_fg(cursor);
    let preview_bg = Color::Indexed(cursor);

    rows.push(Line::from(Span::raw("")));
    rows.push(Line::from(
        vec![
            Span::styled("  ", Theme::instance().text),
            Span::styled(
                "██████████",
                Style::default().bg(preview_bg).fg(preview_fg),
            ),
            Span::raw("  "),
            Span::styled(
                format!("{}  {}  ANSI {}", color_name, hex, cursor),
                Style::default().fg(preview_fg).bg(preview_bg),
            ),
        ],
    ));

    // Prevent overflow on small terminals
    let max_rows = inner.height as usize;
    if rows.len() > max_rows {
        rows.truncate(max_rows);
    }

    f.render_widget(Paragraph::new(rows).block(block), area);
}

// ── Exit confirm ─────────────────────────────────────────────────────────

fn draw_exit_confirm(f: &mut Frame) {
    let area = centered_rect(42, 22, f.size());
    let block = dialog_block("CONFIRMAR SALIDA");

    let text = vec![
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            "  Hay cambios sin guardar.",
            Theme::instance().warning,
        )),
        Line::from(Span::styled(
            "  ¿Salir sin guardar?",
            Theme::instance().warning,
        )),
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            "  [Y] Sí  [N] No  [S] Guardar y salir",
            Theme::instance().text_muted,
        )),
    ];

    f.render_widget(Paragraph::new(text).block(block), area);
}

// ── Logo type select ─────────────────────────────────────────────────────

fn draw_logo_type_dialog(f: &mut Frame, app: &App) {
    let area = centered_rect(52, 32, f.size());
    let block = dialog_block("TIPO DE LOGO");

    let choices = ["Image (PNG, JPG, SVG)", "ASCII art (.txt, .asc)"];
    let mut lines = vec![
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            "  ¿Qué tipo de logo querés usar?",
            Theme::instance().text,
        )),
        Line::from(Span::raw("")),
    ];

    for (i, choice) in choices.iter().enumerate() {
        let sel = i == app.logo_type_choice;
        let style = if sel {
            Theme::instance().selection
        } else {
            Theme::instance().text
        };
        let prefix = if sel { " >" } else { "  " };
        lines.push(Line::from(Span::styled(
            format!(" {}  {}", prefix, choice),
            style,
        )));
    }

    lines.push(Line::from(Span::raw("")));
    if app.logo_type_choice == 0 {
        let caps = app.cached_terminal_caps.as_deref().unwrap_or("Verificando…");
        lines.push(Line::from(Span::styled(
            format!("  Terminal: {}", caps),
            Theme::instance().text_muted,
        )));
        lines.push(Line::from(Span::styled(
            "  Formatos: PNG, JPG, SVG (100-500 px recomendado)",
            Theme::instance().text_muted,
        )));
    } else {
        lines.push(Line::from(Span::styled(
            "  Ancho ≤40 chars, alto 10-20 líneas",
            Theme::instance().text_muted,
        )));
    }

    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(Span::styled(
        "  ↑/↓ seleccionar  Enter continuar  Esc cancelar",
        Theme::instance().text_muted,
    )));

    f.render_widget(Paragraph::new(lines).block(block), area);
}

// ── ASCII preview ────────────────────────────────────────────────────────

fn draw_logo_ascii_preview(f: &mut Frame, app: &App) {
    let area = centered_rect(56, 60, f.size());
    let block = dialog_block("PREVIEW ASCII");
    let inner = block.inner(area);

    let mut lines = vec![
        Line::from(Span::styled(
            "  Preview del archivo ASCII:",
            Theme::instance().text,
        )),
        Line::from(Span::raw("")),
    ];

    if let Some(ref v) = app.logo_ascii_validation {
        lines.push(Line::from(Span::styled(
            format!(
                "  {}×{} ({:.1} KB)",
                v.max_width,
                v.line_count,
                v.content.len() as f64 / 1024.0
            ),
            Theme::instance().text_muted,
        )));

        for w in &v.warnings {
            lines.push(Line::from(Span::styled(
                format!("  ⚠ {}", w),
                Theme::instance().warning,
            )));
        }

        lines.push(Line::from(Span::raw("")));

        let preview = crate::logos::ascii_preview(&v.lines, 10);
        for raw_line in preview.lines().take(10) {
            let display = if raw_line.len() > (inner.width.saturating_sub(4)) as usize {
                let max = inner.width.max(1).saturating_sub(4) as usize;
                format!("{}…", &raw_line[..max])
            } else {
                raw_line.to_string()
            };
            lines.push(Line::from(Span::styled(
                format!("  {}", display),
                Theme::instance().preview_text,
            )));
        }

        if v.line_count > 10 {
            lines.push(Line::from(Span::styled(
                format!("  … y {} líneas más", v.line_count - 10),
                Theme::instance().text_muted,
            )));
        }
    }

    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(Span::styled(
        "  [Y] Aplicar  [N] Otro archivo  [S] Buscar online  [Esc] Cancelar",
        Theme::instance().text_muted,
    )));

    f.render_widget(Paragraph::new(lines).block(block), area);
}

// ── Logo web search ──────────────────────────────────────────────────────

fn draw_logo_search_dialog(f: &mut Frame, app: &App) {
    let area = centered_rect(60, 56, f.size());
    let block = dialog_block("BUSCAR LOGO ONLINE");

    let mut lines = vec![Line::from(Span::raw(""))];

    if app.logo_search_query.is_empty() && app.logo_search_results.is_empty() {
        lines.push(Line::from(Span::raw("  Término de búsqueda:")));
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            format!(" > {}", app.logo_search_query),
            Theme::instance().input_text,
        )));
        lines.push(Line::from(Span::styled("  _", Theme::instance().text)));
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            "  Ej: arch linux logo, catppuccin neofetch ascii",
            Theme::instance().text_muted,
        )));
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            "  [Enter] Buscar  [Esc] Volver",
            Theme::instance().text_muted,
        )));
    } else if app.logo_downloading {
        lines.push(Line::from(Span::styled(
            "  Descargando…",
            Theme::instance().dialog_title,
        )));
    } else if let Some(ref err) = app.logo_search_error {
        lines.push(Line::from(Span::styled(
            format!("  ⚠ {}", err),
            Theme::instance().error,
        )));
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            "  [Enter] Reintentar  [Esc] Volver",
            Theme::instance().text_muted,
        )));
    } else {
        lines.push(Line::from(Span::styled(
            format!(
                "  Resultados para '{}' ({} encontrados):",
                app.logo_search_query,
                app.logo_search_results.len()
            ),
            Theme::instance().text,
        )));
        lines.push(Line::from(Span::raw("")));

        for (i, r) in app.logo_search_results.iter().enumerate().take(8) {
            let style = if i == app.logo_selected_result {
                Theme::instance().selection
            } else {
                Theme::instance().text
            };
            let arrow = if i == app.logo_selected_result {
                '>'
            } else {
                ' '
            };
            lines.push(Line::from(Span::styled(
                format!(" {}  {}", arrow, r.name),
                style,
            )));
        }

        if app.logo_search_results.len() > 8 {
            lines.push(Line::from(Span::styled(
                format!("  … y {} más", app.logo_search_results.len() - 8),
                Theme::instance().text_muted,
            )));
        }

        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            "  ↑/↓ navegar  [Enter] Descargar y aplicar  [Esc] Volver",
            Theme::instance().text_muted,
        )));
    }

    f.render_widget(Paragraph::new(lines).block(block), area);
}

// ── Preset diff ──────────────────────────────────────────────────────────

fn draw_preset_diff_dialog(f: &mut Frame, app: &App) {
    let name = if app.preset_diff_index < app.preset_store.presets.len() {
        &app.preset_store.presets[app.preset_diff_index].name
    } else {
        "?"
    };

    let area = centered_rect(52, 36, f.size());
    let block = dialog_block(&format!("APLICAR '{}'", name));

    let mut lines = vec![
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            "  Cambios respecto a la config actual:",
            Theme::instance().text,
        )),
        Line::from(Span::raw("")),
    ];

    if !app.preset_panel.diff_modules_on.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("  Activar:  {}", app.preset_panel.diff_modules_on.join(", ")),
            Theme::instance().success,
        )));
    }
    if !app.preset_panel.diff_modules_off.is_empty() {
        lines.push(Line::from(Span::styled(
            format!("  Desactivar: {}", app.preset_panel.diff_modules_off.join(", ")),
            Theme::instance().error,
        )));
    }
    if app.preset_panel.diff_modules_on.is_empty() && app.preset_panel.diff_modules_off.is_empty() {
        lines.push(Line::from(Span::styled(
            "  Sin cambios en módulos (misma selección).",
            Theme::instance().text_muted,
        )));
    }

    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(Span::styled(
        "  [Y] Aplicar  [N] Cancelar  [Esc] Volver",
        Theme::instance().text_muted,
    )));

    f.render_widget(Paragraph::new(lines).block(block), area);
}

// ── Generic path dialog ──────────────────────────────────────────────────

fn draw_path_dialog(
    title: &str,
    hint: &str,
    value: &str,
    error: &Option<String>,
    f: &mut Frame,
) {
    let area = centered_rect(55, 24, f.size());
    let block = dialog_block(title);

    let mut lines = vec![
        Line::from(Span::raw("")),
        Line::from(Span::raw("  Ruta del archivo:")),
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            format!(" > {}", value),
            Theme::instance().input_text,
        )),
        Line::from(Span::styled("  _", Theme::instance().text)),
        Line::from(Span::raw("")),
        Line::from(Span::styled(hint, Theme::instance().text_muted)),
    ];

    if let Some(ref e) = *error {
        lines.push(Line::from(Span::raw("")));
        lines.push(Line::from(Span::styled(
            format!("  ⚠ {}", e),
            Theme::instance().error,
        )));
    }

    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(Span::styled(
        "  [Enter] Confirmar  [Esc] Cancelar",
        Theme::instance().text_muted,
    )));

    f.render_widget(Paragraph::new(lines).block(block), area);
}

fn draw_logo_path_dialog(f: &mut Frame, app: &App) {
    let label = match app.logo_type_choice {
        0 => "Image (PNG, JPG, SVG)",
        1 => "ASCII art (.txt, .asc)",
        _ => "Archivo",
    };
    draw_path_dialog(
        &format!("LOGO - {}", label),
        "  Ruta al archivo. Ej: ~/.config/fastfetch/logo.txt  [Tab] Buscar online",
        &app.path_input,
        &app.path_error,
        f,
    );
}

fn draw_preset_export_dialog(f: &mut Frame, app: &App) {
    let name = if app.preset_export_index < app.preset_store.presets.len() {
        &app.preset_store.presets[app.preset_export_index].name
    } else {
        "?"
    };
    draw_path_dialog(
        &format!("EXPORTAR '{}'", name),
        "  Ruta de destino. Ej: ~/mis-presets/minimal.json",
        &app.path_input,
        &app.path_error,
        f,
    );
}

fn draw_preset_import_dialog(f: &mut Frame, app: &App) {
    if app.preset_import_name_editing {
        draw_preset_import_name_dialog(f, app);
    } else {
        draw_path_dialog(
            "IMPORTAR PRESET",
            "  Ruta al archivo JSON. Ej: ~/Downloads/preset.json",
            &app.path_input,
            &app.path_error,
            f,
        );
    }
}

fn draw_preset_import_name_dialog(f: &mut Frame, app: &App) {
    let area = centered_rect(42, 22, f.size());
    let block = dialog_block("NOMBRE DEL PRESET");

    let text = vec![
        Line::from(Span::raw("")),
        Line::from(Span::raw("  Nombre para el preset importado:")),
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            format!(" > {}", app.preset_import_name),
            Theme::instance().input_text,
        )),
        Line::from(Span::styled("  _", Theme::instance().text)),
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            "  [Enter] Importar  [Esc] Cancelar",
            Theme::instance().text_muted,
        )),
    ];

    f.render_widget(Paragraph::new(text).block(block), area);
}

/// Pick a contrasting foreground color (black or white) for a given 256-color index
fn pick_contrast_fg(idx: u8) -> Color {
    if idx < 8 || (232..244).contains(&idx) {
        Color::White
    } else if (8..16).contains(&idx) || (244..=255).contains(&idx) {
        Color::Black
    } else {
        let n = idx - 16;
        let r = n / 36;
        let g = (n % 36) / 6;
        let b = n % 6;
        if r + g + b > 10 {
            Color::Black
        } else {
            Color::White
        }
    }
}

fn draw_preset_save_dialog(f: &mut Frame, app: &App) {
    let area = centered_rect(42, 22, f.size());
    let block = dialog_block("GUARDAR PRESET");

    let text = vec![
        Line::from(Span::raw("")),
        Line::from(Span::raw("  Nombre del preset:")),
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            format!(" > {}", app.preset_panel.save_name),
            Theme::instance().input_text,
        )),
        Line::from(Span::styled("  _", Theme::instance().text)),
        Line::from(Span::raw("")),
        Line::from(Span::styled(
            "  [Enter] Guardar  [Esc] Cancelar",
            Theme::instance().text_muted,
        )),
    ];

    f.render_widget(Paragraph::new(text).block(block), area);
}
