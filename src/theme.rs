use ratatui::style::{Color, Modifier, Style};

/// Semantic color tokens for the entire TUI.
///
/// Naming convention:
///   `text`          — primary content (terminal default)
///   `text_muted`    — secondary/labels (DarkGray)
///   `text_disabled` — disabled/inactive items
///   `border`        — inactive panel border (Gray)
///   `border_focused`— active panel border (Cyan accent)
///   `accent`        — interactive/prominent elements (Cyan)
///   `selection`     — selected item in focused panel (REVERSED + Yellow)
///   `selection_inactive` — selected item when panel is not focused (Yellow)
///   `success`       — positive feedback (Green)
///   `warning`       — caution (Yellow)
///   `error`         — failure/destructive (Red bold)
///   `status_*`      — bottom bar roles
///
/// All colors use the ANSI 16-color palette so they adapt to
/// both light and dark terminal themes. The base text uses
/// `Color::Reset` to inherit the terminal's default fg/bg.
pub struct Theme {
    // ── Panel chrome ────────────────────────────────────────────────
    pub border: Style,
    pub border_focused: Style,
    pub title: Style,
    pub title_inactive: Style,

    // ── Text ────────────────────────────────────────────────────────
    pub text: Style,
    pub text_muted: Style,
    pub text_disabled: Style,

    // ── Interactive states ──────────────────────────────────────────
    pub selection: Style,
    pub selection_inactive: Style,

    // ── Semantic feedback ───────────────────────────────────────────
    pub success: Style,
    pub warning: Style,
    pub error: Style,

    // ── Status bar ──────────────────────────────────────────────────
    pub status_bar: Style,
    pub status_bar_dirty: Style,
    pub status_dirty_text: Style,

    // ── Preview ─────────────────────────────────────────────────────
    pub preview_text: Style,
    pub preview_error: Style,

    // ── Dialogs ─────────────────────────────────────────────────────
    pub dialog_border: Style,
    pub dialog_title: Style,
    pub input_text: Style,

    // ── Color picker ────────────────────────────────────────────────
    pub picker_label: Style,
}

impl Theme {
    fn new() -> Self {
        let cyan = Color::Cyan;
        let yellow = Color::Yellow;
        let dark_gray = Color::DarkGray;
        let gray = Color::Gray;
        let red = Color::Red;
        let green = Color::Green;
        let black = Color::Black;

        Self {
            // Panel chrome
            border: Style::default().fg(gray),
            border_focused: Style::default().fg(cyan),
            title: Style::default().fg(cyan).add_modifier(Modifier::BOLD),
            title_inactive: Style::default().fg(dark_gray),

            // Text — use terminal defaults so it works on light & dark
            text: Style::default(),
            text_muted: Style::default().fg(dark_gray),
            text_disabled: Style::default().fg(dark_gray),

            // Interactive — Yellow selection on REVERSED bg
            selection: Style::default()
                .fg(yellow)
                .add_modifier(Modifier::REVERSED),
            selection_inactive: Style::default().fg(yellow),

            // Semantic
            success: Style::default().fg(green),
            warning: Style::default().fg(yellow),
            error: Style::default().fg(red).add_modifier(Modifier::BOLD),

            // Status bar
            status_bar: Style::default().fg(black).bg(cyan),
            status_bar_dirty: Style::default().fg(black).bg(yellow),
            status_dirty_text: Style::default()
                .fg(red)
                .bg(yellow)
                .add_modifier(Modifier::BOLD),

            // Preview
            preview_text: Style::default(),
            preview_error: Style::default().fg(red).add_modifier(Modifier::BOLD),

            // Dialogs
            dialog_border: Style::default().fg(cyan),
            dialog_title: Style::default().fg(cyan).add_modifier(Modifier::BOLD),
            input_text: Style::default().fg(yellow),

            // Color picker
            picker_label: Style::default().fg(dark_gray),
        }
    }

    pub fn instance() -> &'static Self {
        static INST: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
        INST.get_or_init(Theme::new)
    }
}
