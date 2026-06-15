use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::env;
use crate::colors::normalize_color;

/// The fastfetch config format we care about
/// We use serde_json::Value internally for round-trip preservation of unknown fields
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FastfetchRawConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<serde_json::Value>,
    #[serde(default)]
    pub modules: Vec<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "$schema")]
    pub schema: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// Per-module color override
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleColor {
    pub module: String,
    pub key: String,
    pub value: String,
}

/// Flat internal config state (convenient for TUI)
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub raw: FastfetchRawConfig,
    pub logo_source: String,
    pub separator: String,
    pub padding_left: u8,
    pub padding_right: u8,
    pub global_key_color: String,
    pub global_value_color: String,
}

impl AppConfig {
    /// Path to fastfetch config: $XDG_CONFIG_HOME/fastfetch/config.jsonc
    pub fn config_path() -> Result<PathBuf> {
        let xdg_config = env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                PathBuf::from(home).join(".config")
            });
        Ok(xdg_config.join("fastfetch").join("config.jsonc"))
    }

    /// Load and parse fastfetch config
    pub fn load() -> Result<Self> {
        let path = Self::config_path()?;

        let raw_json = if path.exists() {
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("No se pudo leer: {}", path.display()))?;
            let stripped = strip_json_comments(&raw);
            serde_json::from_str(&stripped)
                .with_context(|| format!("No se pudo parsear JSON en {}", path.display()))?
        } else {
            serde_json::json!({
                "modules": ["title", "separator", "os", "host", "kernel", "uptime", "packages", "shell", "cpu", "gpu", "memory", "disk", "terminal", "colors"]
            })
        };

        let raw: FastfetchRawConfig = serde_json::from_value(raw_json)
            .context("Error al deserializar el config de fastfetch")?;

        let mut config = Self {
            logo_source: "auto".to_string(),
            separator: " : ".to_string(),
            padding_left: 1,
            padding_right: 0,
            global_key_color: "blue".to_string(),
            global_value_color: "cyan".to_string(),
            raw,
        };

        config.extract_fields();
        Ok(config)
    }

    /// Extract known fields from raw JSON into flat state
    fn extract_fields(&mut self) {
        // Logo source
        if let Some(logo) = &self.raw.logo {
            if let Some(source) = logo.get("source").and_then(|v| v.as_str()) {
                self.logo_source = source.to_string();
            }
            if let Some(padding) = logo.get("padding") {
                if let Some(left) = padding.get("left").and_then(|v| v.as_u64()) {
                    self.padding_left = left as u8;
                }
                if let Some(right) = padding.get("right").and_then(|v| v.as_u64()) {
                    self.padding_right = right as u8;
                }
            }
        }

        // Display settings
        if let Some(display) = &self.raw.display {
            if let Some(sep) = display.get("separator").and_then(|v| v.as_str()) {
                self.separator = sep.to_string();
            }
            if let Some(padding) = display.get("padding") {
                if let Some(left) = padding.get("left").and_then(|v| v.as_u64()) {
                    self.padding_left = left as u8;
                }
                if let Some(right) = padding.get("right").and_then(|v| v.as_u64()) {
                    self.padding_right = right as u8;
                }
            }
            if let Some(color) = display.get("color") {
                if let Some(keys) = color.get("keys").and_then(|v| v.as_str()) {
                    self.global_key_color = normalize_color(keys);
                }
                if let Some(values) = color.get("values").and_then(|v| v.as_str()) {
                    self.global_value_color = normalize_color(values);
                }
            }
        }
    }

    /// Extract module names (and per-module colors) from the raw config
    pub fn extract_modules(&self) -> (Vec<String>, Vec<ModuleColor>) {
        let mut names = Vec::new();
        let mut module_colors = Vec::new();

        for entry in &self.raw.modules {
            match entry {
                serde_json::Value::String(name) => {
                    names.push(format_name(name));
                }
                serde_json::Value::Object(obj) => {
                    if let Some(type_) = obj.get("type").and_then(|v| v.as_str()) {
                        names.push(format_name(type_));
                        let key = normalize_color(obj.get("keyColor").and_then(|v| v.as_str()).unwrap_or(""));
                        let value = normalize_color(obj.get("valueColor").and_then(|v| v.as_str()).unwrap_or(""));
                        if !key.is_empty() || !value.is_empty() {
                            module_colors.push(ModuleColor {
                                module: format_name(type_),
                                key,
                                value,
                            });
                        }
                    }
                }
                _ => {}
            }
        }

        (names, module_colors)
    }

    /// Build the fastfetch JSON config for saving or preview
    pub fn build_json(
        &self,
        enabled_modules: &[String],
        module_colors: &[ModuleColor],
    ) -> serde_json::Value {
        let mut config = serde_json::json!({});

        // Preserve schema if present
        if let Some(schema) = &self.raw.schema {
            config["$schema"] = serde_json::Value::String(schema.clone());
        }

        // Logo
        let mut logo = serde_json::json!({});
        if !self.logo_source.is_empty() && self.logo_source != "none" && self.logo_source != "auto" {
            logo["source"] = serde_json::Value::String(self.logo_source.clone());
        }
        if self.padding_left > 0 || self.padding_right > 0 {
            logo["padding"] = serde_json::json!({
                "top": 0,
                "left": self.padding_left,
                "right": self.padding_right,
            });
        }
        // Logo colors: map global key/value colors to logo color slots so the
        // logo changes when the user adjusts Key col / Val col in the appearance panel.
        let k = normalize_color(&self.global_key_color);
        let v = normalize_color(&self.global_value_color);
        let has_k = !k.is_empty();
        let has_v = !v.is_empty();
        if has_k || has_v {
            let mut logo_color = serde_json::json!({});
            if has_k {
                logo_color["1"] = serde_json::Value::String(k.clone());
                logo_color["3"] = serde_json::Value::String(k);
            }
            if has_v {
                logo_color["2"] = serde_json::Value::String(v.clone());
                logo_color["4"] = serde_json::Value::String(v);
            }
            logo["color"] = logo_color;
        }
        if logo.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
            config["logo"] = logo;
        }

        // Display (only include properties valid in fastfetch >= 2.0)
        let mut display = serde_json::json!({});
        display["separator"] = serde_json::Value::String(self.separator.clone());
        let mut color = serde_json::json!({});
        if !self.global_key_color.is_empty() {
            color["keys"] = serde_json::Value::String(normalize_color(&self.global_key_color));
            color["title"] = serde_json::Value::String(normalize_color(&self.global_key_color));
        }
        if !self.global_value_color.is_empty() {
            color["values"] = serde_json::Value::String(normalize_color(&self.global_value_color));
        }
        if color.as_object().map(|o| !o.is_empty()).unwrap_or(false) {
            display["color"] = color;
        }
        config["display"] = display;

        // Modules - serialize with per-module colors
        let modules: Vec<serde_json::Value> = enabled_modules.iter().map(|name| {
            let mc = module_colors.iter().find(|c| c.module == *name);
            if let Some(c) = mc {
                if !c.key.is_empty() || !c.value.is_empty() {
                    let mut obj = serde_json::Map::new();
                    obj.insert("type".into(), serde_json::Value::String(name.to_lowercase()));
                    if !c.key.is_empty() {
                        obj.insert("keyColor".into(), serde_json::Value::String(normalize_color(&c.key)));
                    }
                    if !c.value.is_empty() {
                        obj.insert("valueColor".into(), serde_json::Value::String(normalize_color(&c.value)));
                    }
                    return serde_json::Value::Object(obj);
                }
            }
            serde_json::Value::String(name.to_lowercase())
        }).collect();
        config["modules"] = serde_json::Value::Array(modules);

        // Preserve extra fields
        for (key, val) in &self.raw.extra {
            config[key] = val.clone();
        }

        config
    }

    /// Save config back to disk
    pub fn save(
        &self,
        enabled_modules: &[String],
        module_colors: &[ModuleColor],
    ) -> Result<()> {
        let json = self.build_json(enabled_modules, module_colors);
        let path = Self::config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = serde_json::to_string_pretty(&json)?;
        fs::write(&path, body)?;
        Ok(())
    }
}

/// Built-in module names (canonical list)
pub const BUILTIN_MODULES: &[&str] = &[
    "title", "separator", "os", "host", "kernel", "uptime",
    "packages", "shell", "cpu", "gpu", "memory", "disk",
    "terminal", "colors", "battery", "localip", "weather",
];

/// Common logo names + custom file option
pub const LOGO_OPTIONS: &[&str] = &[
    "auto", "none", "arch", "ubuntu", "debian", "fedora",
    "nixos", "void", "macos", "windows", "nixos_small",
    "arch_small", "ubuntu_small", "debian_small",
    "📁 custom...",
];

/// Check if a logo option is the "custom file" marker
pub fn is_custom_logo_option(option: &str) -> bool {
    option.starts_with("📁") || option == "custom..."
}



/// Common separator options
pub const SEPARATOR_OPTIONS: &[&str] = &[
    " : ", " -> ", " ─ ", " • ", " | ", " :: ", " ⟩ ",
    " ┊ ", " ❯ ", " :: ", " — ", "",
];

/// Format module name: "cpu" -> "CPU", "localip" -> "LocalIP"
pub(crate) fn format_name(name: &str) -> String {
    let lower = name.to_lowercase();
    match lower.as_str() {
        "cpu" => "CPU".to_string(),
        "gpu" => "GPU".to_string(),
        "os" => "OS".to_string(),
        "localip" => "LocalIP".to_string(),
        _ => {
            let mut chars = lower.chars();
            match chars.next() {
                None => String::new(),
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            }
        }
    }
}

/// Strip JSONC comments and trailing commas from a string
/// Handles:
/// - Line comments (// ...)
/// - Block comments (/* ... */)
/// - Trailing commas before ] or } (valid in JSONC, invalid in JSON)
/// - Commas inside strings are preserved
pub fn strip_json_comments(content: &str) -> String {
    let mut result = String::with_capacity(content.len());
    let mut in_string = false;
    let mut in_line_comment = false;
    let mut in_block_comment = false;
    let mut prev_char: char = '\0';

    let chars: Vec<char> = content.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];

        if in_line_comment {
            if c == '\n' {
                in_line_comment = false;
                result.push(c);
            }
            i += 1;
            continue;
        }

        if in_block_comment {
            if c == '/' && prev_char == '*' {
                in_block_comment = false;
            }
            prev_char = c;
            i += 1;
            continue;
        }

        if c == '"' && prev_char != '\\' {
            in_string = !in_string;
        }

        if !in_string {
            if c == '/' && i + 1 < chars.len() {
                if chars[i + 1] == '/' {
                    in_line_comment = true;
                    i += 2;
                    continue;
                }
                if chars[i + 1] == '*' {
                    in_block_comment = true;
                    i += 2;
                    continue;
                }
            }

            // Strip trailing comma before ] or }
            if c == ',' {
                // Peek ahead skipping whitespace
                let mut j = i + 1;
                while j < chars.len() && (chars[j] == ' ' || chars[j] == '\t' || chars[j] == '\n' || chars[j] == '\r') {
                    j += 1;
                }
                if j < chars.len() && (chars[j] == ']' || chars[j] == '}') {
                    // Skip this comma entirely
                    prev_char = c;
                    i += 1;
                    continue;
                }
            }
        }

        result.push(c);
        prev_char = c;
        i += 1;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plain_json_preserved() {
        let input = "{\"key\": \"value\", \"num\": 42}";
        assert_eq!(strip_json_comments(input), input);
    }

    #[test]
    fn test_line_comment_removed() {
        let input = "{\n  // this is a comment\n  \"key\": \"value\"\n}";
        // Comment line replaced with blank line (newline preserved)
        let expected = "{\n  \n  \"key\": \"value\"\n}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_block_comment_removed() {
        let input = "{\n  /* block comment */\n  \"key\": \"value\"\n}";
        // Block comment removed, newline after preserved
        let expected = "{\n  \n  \"key\": \"value\"\n}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_multi_line_block_comment() {
        let input = "{\n  /* multi\n     line */\n  \"key\": \"value\"\n}";
        // Multi-line block comment removed, trailing newlines preserved
        let expected = "{\n  \n  \"key\": \"value\"\n}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_trailing_comma_array() {
        let input = "{\"arr\": [1, 2, 3,]}";
        let expected = "{\"arr\": [1, 2, 3]}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_trailing_comma_object() {
        let input = "{\"a\": 1, \"b\": 2,}";
        let expected = "{\"a\": 1, \"b\": 2}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_trailing_comma_with_whitespace() {
        let input = "{\"arr\": [1, 2,   ]}";
        // Comma removed, whitespace after it preserved
        let expected = "{\"arr\": [1, 2   ]}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_comment_in_string_preserved() {
        let input = "{\"url\": \"http://example.com/foo\"}";
        assert_eq!(strip_json_comments(input), input);
    }

    #[test]
    fn test_trailing_comma_nested() {
        let input = "{\"arr\": [1, [2,], 3]}";
        let expected = "{\"arr\": [1, [2], 3]}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_empty_input() {
        assert_eq!(strip_json_comments(""), "");
    }

    #[test]
    fn test_comment_and_trailing_comma() {
        let input = "{\n  // comment\n  \"a\": 1,\n  \"b\": 2,\n}";
        // Comment removed (newline preserved), trailing commas removed
        let expected = "{\n  \n  \"a\": 1,\n  \"b\": 2\n}";
        assert_eq!(strip_json_comments(input), expected);
    }

    #[test]
    fn test_realistic_config() {
        let input = "{\n  \"logo\": {\n    \"source\": \"arch\",\n    \"padding\": { \"left\": 2, },\n  },\n  \"modules\": [\n    \"os\",\n    \"memory\",\n  ],\n}";
        let result = strip_json_comments(input);
        assert!(!result.contains(",}"));
        assert!(!result.contains(",]"));
        let parsed: serde_json::Value = serde_json::from_str(&result)
            .expect("Result should be valid JSON");
        assert!(parsed.get("logo").is_some());
        assert!(parsed.get("modules").is_some());
    }
}
