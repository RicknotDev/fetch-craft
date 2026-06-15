use crate::config::{ModuleColor, BUILTIN_MODULES};
use crate::config::format_name;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct ModuleItem {
    pub name: String,
    pub enabled: bool,
    pub color_key: String,
    pub color_value: String,
    pub alignment: Alignment,
}

#[derive(Debug, Clone)]
pub struct ModuleList {
    pub items: Vec<ModuleItem>,
    pub selected: usize,
}

impl ModuleList {
    /// Create module list from config's module names and per-module colors
    pub fn from_config(enabled_names: &[String], module_colors: &[ModuleColor]) -> Self {
        // Use the canonical module list, but mark those in enabled_names as enabled
        let items: Vec<ModuleItem> = BUILTIN_MODULES
            .iter()
            .map(|name| {
                let name_str = name.to_string();
                let enabled = enabled_names.iter().any(|n| n.eq_ignore_ascii_case(&name_str));
                let mc = module_colors.iter().find(|c| c.module.eq_ignore_ascii_case(&name_str));
                let (key, value) = match mc {
                    Some(c) => (c.key.clone(), c.value.clone()),
                    None => (String::new(), String::new()),
                };

                ModuleItem {
                    name: format_name(name),
                    enabled,
                    color_key: key,
                    color_value: value,
                    alignment: Alignment::Left,
                }
            })
            .collect();

        Self { items, selected: 0 }
    }

    pub fn next(&mut self) {
        if !self.items.is_empty() {
            self.selected = (self.selected + 1) % self.items.len();
        }
    }

    pub fn previous(&mut self) {
        if !self.items.is_empty() {
            self.selected = if self.selected == 0 {
                self.items.len() - 1
            } else {
                self.selected - 1
            };
        }
    }

    pub fn toggle_selected(&mut self) {
        if let Some(item) = self.items.get_mut(self.selected) {
            item.enabled = !item.enabled;
        }
    }

    pub fn move_up(&mut self) {
        if self.selected > 0 {
            self.items.swap(self.selected, self.selected - 1);
            self.selected -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected + 1 < self.items.len() {
            self.items.swap(self.selected, self.selected + 1);
            self.selected += 1;
        }
    }

    pub fn toggle_all(&mut self) {
        let all_enabled = self.items.iter().all(|m| m.enabled);
        for item in &mut self.items {
            item.enabled = !all_enabled;
        }
    }

    /// Get enabled module names in current order
    pub fn enabled_names(&self) -> Vec<String> {
        self.items
            .iter()
            .filter(|item| item.enabled)
            .map(|item| item.name.clone())
            .collect()
    }

    /// Get per-module colors for enabled modules
    pub fn to_colors(&self) -> Vec<ModuleColor> {
        self.items
            .iter()
            .filter(|item| item.enabled && (!item.color_key.is_empty() || !item.color_value.is_empty()))
            .map(|item| ModuleColor {
                module: item.name.clone(),
                key: item.color_key.clone(),
                value: item.color_value.clone(),
            })
            .collect()
    }
}


