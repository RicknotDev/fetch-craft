use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::env;
use rand::seq::SliceRandom;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresetStore {
    pub presets: Vec<Preset>,
}

impl PresetStore {
    pub fn load() -> Self {
        let path = Self::store_path();
        if !path.exists() {
            let mut store = Self { presets: vec![] };
            store.load_builtins();
            return store;
        }

        let mut store = match fs::read_to_string(&path) {
            Ok(body) => serde_json::from_str(&body).unwrap_or(Self { presets: vec![] }),
            Err(_) => Self { presets: vec![] },
        };
        store.load_builtins();
        store
    }

    fn load_builtins(&mut self) {
        for preset in BUILTIN_PRESETS.iter() {
            if !self.presets.iter().any(|p| p.name == preset.name) {
                self.presets.push(preset.clone());
            }
        }
    }

    pub fn save(&self) {
        let path = Self::store_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(body) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, body);
        }
    }

    pub fn add(&mut self, name: &str, config: &serde_json::Value) {
        self.presets.retain(|p| p.name != name);
        self.presets.push(Preset {
            name: name.to_string(),
            config: config.clone(),
        });
        self.save();
    }

    pub fn delete(&mut self, index: usize) {
        if index < self.presets.len() {
            let is_builtin = BUILTIN_PRESETS.iter().any(|b| {
                self.presets.get(index).map(|p| p.name == b.name).unwrap_or(false)
            });
            if !is_builtin {
                self.presets.remove(index);
                self.save();
            }
        }
    }

    pub fn get(&self, index: usize) -> Option<&Preset> {
        self.presets.get(index)
    }

    pub fn get_random(&self) -> Option<&Preset> {
        let mut rng = rand::thread_rng();
        self.presets.choose(&mut rng)
    }

    pub fn export_to_file(&self, index: usize, path: &PathBuf) -> anyhow::Result<()> {
        if let Some(preset) = self.presets.get(index) {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let body = serde_json::to_string_pretty(&preset.config)?;
            fs::write(path, body)?;
        }
        Ok(())
    }

    pub fn import_from_file(&mut self, name: &str, path: &PathBuf) -> anyhow::Result<()> {
        let body = fs::read_to_string(path)?;
        let config: serde_json::Value = serde_json::from_str(&body)?;
        self.add(name, &config);
        Ok(())
    }

    fn store_path() -> PathBuf {
        let xdg_config = env::var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let home = env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
                PathBuf::from(home).join(".config")
            });
        xdg_config.join("fetch-craft").join("presets.json")
    }
}

/// Preset panel state
#[derive(Debug, Clone)]
pub struct PresetPanel {
    pub selected: usize,
    pub show_save_dialog: bool,
    pub save_name: String,
    pub message: Option<String>,
    pub show_diff: bool,
    pub diff_modules_on: Vec<String>,
    pub diff_modules_off: Vec<String>,
}

impl PresetPanel {
    pub fn new() -> Self {
        Self {
            selected: 0,
            show_save_dialog: false,
            save_name: String::new(),
            message: None,
            show_diff: false,
            diff_modules_on: vec![],
            diff_modules_off: vec![],
        }
    }

    pub fn next(&mut self, len: usize) {
        if len > 0 {
            self.selected = (self.selected + 1).min(len - 1);
        }
    }

    pub fn previous(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn open_save_dialog(&mut self) {
        self.show_save_dialog = true;
        self.save_name = String::new();
    }

    pub fn close_save_dialog(&mut self) {
        self.show_save_dialog = false;
    }

    pub fn compute_diff(&mut self, preset: &Preset, current_modules: &[String]) {
        let preset_modules: Vec<String> = preset.config["modules"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|m| match m {
                        serde_json::Value::String(s) => Some(s.clone()),
                        serde_json::Value::Object(obj) => {
                            obj.get("type").and_then(|v| v.as_str()).map(|s| s.to_string())
                        }
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default();

        self.diff_modules_on = preset_modules
            .iter()
            .filter(|m| !current_modules.iter().any(|c| c.eq_ignore_ascii_case(m)))
            .cloned()
            .collect();

        self.diff_modules_off = current_modules
            .iter()
            .filter(|m| !preset_modules.iter().any(|p| p.eq_ignore_ascii_case(m)))
            .cloned()
            .collect();
    }
}

/// Built-in visual presets
pub static BUILTIN_PRESETS: std::sync::LazyLock<Vec<Preset>> = std::sync::LazyLock::new(|| {
    vec![
        Preset {
            name: "minimal".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "shell", "cpu", "memory"]
            }),
        },
        Preset {
            name: "rice".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "host", "kernel", "uptime", "packages", "shell", "cpu", "gpu", "memory", "disk", "terminal", "colors"],
                "display": {
                    "separator": " -> ",
                    "color": { "keys": "cyan", "values": "white" }
                }
            }),
        },
        Preset {
            name: "sysinfo".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "host", "kernel", "uptime", "cpu", "gpu", "memory", "disk", "localip", "battery"]
            }),
        },
        Preset {
            name: "dev".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "shell", "terminal", "packages", "cpu", "memory", "disk", "colors"]
            }),
        },
        Preset {
            name: "catppuccin".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "host", "kernel", "uptime", "packages", "shell", "cpu", "gpu", "memory", "disk", "terminal", "colors"],
                "display": {
                    "separator": " ┊ ",
                    "color": {
                        "keys": "@51",
                        "values": "@117"
                    }
                }
            }),
        },
        Preset {
            name: "gruvbox".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "host", "kernel", "uptime", "packages", "shell", "cpu", "gpu", "memory", "disk", "terminal", "colors"],
                "display": {
                    "separator": " ─ ",
                    "color": {
                        "keys": "@214",
                        "values": "@142"
                    }
                }
            }),
        },
        Preset {
            name: "nord".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "host", "kernel", "uptime", "packages", "shell", "cpu", "gpu", "memory", "disk", "terminal", "colors"],
                "display": {
                    "separator": " :: ",
                    "color": {
                        "keys": "@67",
                        "values": "@109"
                    }
                }
            }),
        },
        Preset {
            name: "dracula".into(),
            config: serde_json::json!({
                "modules": ["title", "separator", "os", "host", "kernel", "uptime", "packages", "shell", "cpu", "gpu", "memory", "disk", "terminal", "colors"],
                "display": {
                    "separator": " • ",
                    "color": {
                        "keys": "@141",
                        "values": "@212"
                    }
                }
            }),
        },
    ]
});


