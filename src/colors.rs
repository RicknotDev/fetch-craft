/// Build a list of common/named colors for quick selection
pub const COMMON_COLORS: &[(&str, u8)] = &[
    ("black", 0),
    ("red", 1),
    ("green", 2),
    ("yellow", 3),
    ("blue", 4),
    ("magenta", 5),
    ("cyan", 6),
    ("white", 7),
    ("bright_black", 8),
    ("bright_red", 9),
    ("bright_green", 10),
    ("bright_yellow", 11),
    ("bright_blue", 12),
    ("bright_magenta", 13),
    ("bright_cyan", 14),
    ("bright_white", 15),
];

/// Normalize a fastfetch color value string.
/// - If it's a bare number (e.g. "51"), converts to "@51"
/// - If it's already "@N" format, keeps it
/// - Converts "bright black" (space) to "bright_black" (underscore) for fastfetch
/// - Named colors and hex colors are left unchanged
pub fn normalize_color(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.starts_with('@') {
        trimmed.to_string()
    } else if trimmed.parse::<u16>().is_ok() {
        format!("@{}", trimmed)
    } else {
        // Fastfetch expects underscores in bright/dim color names
        trimmed.replace(' ', "_")
    }
}

/// Convert color name string to 256-color index
pub fn color_name_to_index(name: &str) -> u8 {
    // Normalize spaces to underscores so both "bright black" and "bright_black" work
    let normalized = name.to_lowercase().replace(' ', "_");
    for (cn, idx) in COMMON_COLORS {
        if cn == &normalized {
            return *idx;
        }
    }
    // Handle @ prefix for 256-color indices (e.g. "@51")
    if let Some(stripped) = normalized.strip_prefix('@') {
        if let Ok(n) = stripped.parse::<u8>() {
            return n;
        }
    }
    // Try to parse as a plain number
    if let Ok(n) = normalized.parse::<u8>() {
        return n;
    }
    // Default to white
    7
}

/// Approximate hex string for a 256-color index (e.g. "#0000ff" for blue).
pub fn color_index_to_hex(index: u8) -> String {
    match index {
        0 => "#000000".to_string(),
        1 => "#800000".to_string(),
        2 => "#008000".to_string(),
        3 => "#808000".to_string(),
        4 => "#000080".to_string(),
        5 => "#800080".to_string(),
        6 => "#008080".to_string(),
        7 => "#c0c0c0".to_string(),
        8 => "#808080".to_string(),
        9 => "#ff0000".to_string(),
        10 => "#00ff00".to_string(),
        11 => "#ffff00".to_string(),
        12 => "#0000ff".to_string(),
        13 => "#ff00ff".to_string(),
        14 => "#00ffff".to_string(),
        15 => "#ffffff".to_string(),
        16..=231 => {
            let n = index - 16;
            let r = n / 36;
            let g = (n % 36) / 6;
            let b = n % 6;
            let r_hex = match r { 0 => "00", 1 => "5f", 2 => "87", 3 => "af", 4 => "d7", 5 => "ff", _ => "00" };
            let g_hex = match g { 0 => "00", 1 => "5f", 2 => "87", 3 => "af", 4 => "d7", 5 => "ff", _ => "00" };
            let b_hex = match b { 0 => "00", 1 => "5f", 2 => "87", 3 => "af", 4 => "d7", 5 => "ff", _ => "00" };
            format!("#{}{}{}", r_hex, g_hex, b_hex)
        }
        232..=255 => {
            let shade = index - 232;
            let val = shade * 10 + 8;
            format!("#{0:02x}{0:02x}{0:02x}", val)
        }
    }
}

/// Convert 256-color index to a valid fastfetch color value.
/// For named colors (0-15) returns the name (e.g. "blue").
/// For 256-color indices (16-255) returns "@N" format (e.g. "@51"),
/// which is the format fastfetch expects for extended palette colors.
pub fn color_index_to_value(index: u8) -> String {
    match index {
        0..=15 => COMMON_COLORS[index as usize].0.to_string(),
        16..=255 => format!("@{}", index),
    }
}

/// Convert 256-color index to a human-readable display name for the UI
pub fn index_to_color_name(index: u8) -> String {
    match index {
        0..=15 => COMMON_COLORS[index as usize].0.to_string(),
        16..=231 => {
            let n = index - 16;
            let r = n / 36;
            let g = (n % 36) / 6;
            let b = n % 6;
            format!("rgb({},{},{})", r * 51, g * 51, b * 51)
        }
        232..=255 => {
            let shade = index - 232;
            let val = shade * 10 + 8;
            format!("gray({})", val)
        }
    }
}

/// Color picker state
#[derive(Debug, Clone)]
pub struct ColorPicker {
    pub active: bool,
    pub selected_index: u8,
    pub cursor_row: u8,
    pub cursor_col: u8,
    /// Which field this picker is for, e.g. "global_key", "global_val", "module:CPU:key"
    pub target: String,
}

impl ColorPicker {
    pub fn new() -> Self {
        Self {
            active: false,
            selected_index: 7, // white
            cursor_row: 0,
            cursor_col: 0,
            target: String::new(),
        }
    }

    pub fn open(&mut self, target: &str, current_color: u8) {
        self.active = true;
        self.target = target.to_string();
        self.selected_index = current_color;
        self.cursor_row = current_color / 16;
        self.cursor_col = current_color % 16;
    }

    pub fn move_cursor(&mut self, dx: i8, dy: i8) {
        let new_col = (self.cursor_col as i8 + dx).clamp(0, 15) as u8;
        let new_row = (self.cursor_row as i8 + dy).clamp(0, 15) as u8;
        self.cursor_col = new_col;
        self.cursor_row = new_row;
        self.selected_index = new_row * 16 + new_col;
    }

    pub fn confirm(&mut self) -> u8 {
        let color = self.selected_index;
        self.active = false;
        color
    }

    pub fn cancel(&mut self) {
        self.active = false;
    }
}
