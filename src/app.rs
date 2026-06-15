use crate::colors::ColorPicker;
use crate::config::{AppConfig, ModuleColor, SEPARATOR_OPTIONS, LOGO_OPTIONS, is_custom_logo_option};
use crate::logos::{LogoSearchResult, AsciiValidation};
use crate::modules::{Alignment, ModuleList};
use crate::presets::{PresetPanel, PresetStore};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Panel {
    Modules,
    Appearance,
    Presets,
    Preview,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppearanceField {
    Logo,
    Separator,
    PaddingLeft,
    PaddingRight,
    GlobalKeyColor,
    GlobalValueColor,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mode {
    Normal,
    ColorPicker,
    ExitConfirm,
    PresetSave,
    LogoPathInput,
    PresetExportPath,
    PresetImportPath,
    LogoTypeSelect,
    LogoAsciiPreview,
    LogoWebSearch,
    PresetDiff,
}

pub struct App {
    // Data
    pub modules: ModuleList,
    pub config: AppConfig,
    pub module_colors: Vec<ModuleColor>,
    pub preset_store: PresetStore,
    pub preset_panel: PresetPanel,

    // Preview
    pub preview_output: String,
    pub preview_error: Option<String>,

    /// Pending color from live color picker preview (target, color_value)
    pub preview_pending_color: Option<(String, String)>,

    // UI state
    pub panel: Panel,
    pub mode: Mode,
    pub dirty: bool,
    pub exiting: bool,

    // Appearance editing
    pub appearance_selected: usize,
    pub logo_index: usize,
    pub separator_index: usize,

    // Color picker
    pub color_picker: ColorPicker,

    // Module colors for the currently selected module
    pub editing_module_color_key: bool,

    // Path input (shared between logo, preset export, and preset import)
    pub path_input: String,
    pub path_error: Option<String>,

    // Import preset name and validated path
    pub preset_import_name: String,
    pub preset_import_name_editing: bool,
    pub preset_import_validated_path: String,

    // Which preset is being exported (index)
    pub preset_export_index: usize,

    // Logo wizard state
    pub logo_type_choice: usize,  // 0 = Image, 1 = ASCII
    pub logo_ascii_validation: Option<AsciiValidation>,
    pub logo_search_query: String,
    pub logo_search_results: Vec<LogoSearchResult>,
    pub logo_selected_result: usize,
    pub logo_search_error: Option<String>,
    pub logo_downloading: bool,
    pub cached_terminal_caps: Option<String>,

    // Preset diff
    pub preset_diff_index: usize,
}

impl App {
    pub fn new() -> anyhow::Result<Self> {
        let config = AppConfig::load()?;
        let (enabled_names, module_colors) = config.extract_modules();
        let modules = ModuleList::from_config(&enabled_names, &module_colors);

        // Find initial indexes for logo and separator
        let logo_index = LOGO_OPTIONS
            .iter()
            .position(|l| *l == config.logo_source.to_lowercase())
            .unwrap_or(0);
        let separator_index = SEPARATOR_OPTIONS
            .iter()
            .position(|s| *s == config.separator)
            .unwrap_or(0);

        Ok(Self {
            modules,
            module_colors,
            config,
            preset_store: PresetStore::load(),
            preset_panel: PresetPanel::new(),
            preview_output: String::new(),
            preview_error: None,
            panel: Panel::Modules,
            mode: Mode::Normal,
            dirty: false,
            exiting: false,
            appearance_selected: 0,
            logo_index,
            separator_index,
            color_picker: ColorPicker::new(),
            editing_module_color_key: true,
            path_input: String::new(),
            path_error: None,
            preset_import_name: String::new(),
            preset_import_name_editing: false,
            preset_import_validated_path: String::new(),
            preset_export_index: 0,
            logo_type_choice: 0,
            logo_ascii_validation: None,
            logo_search_query: String::new(),
            logo_search_results: vec![],
            logo_selected_result: 0,
            logo_search_error: None,
            logo_downloading: false,
            cached_terminal_caps: None,
            preset_diff_index: 0,
            preview_pending_color: None,
        })
    }

    pub fn next_panel(&mut self) {
        if self.mode != Mode::Normal {
            return;
        }
        self.panel = match self.panel {
            Panel::Modules => Panel::Appearance,
            Panel::Appearance => Panel::Presets,
            Panel::Presets => Panel::Preview,
            Panel::Preview => Panel::Modules,
        };
    }

    pub fn previous_panel(&mut self) {
        if self.mode != Mode::Normal {
            return;
        }
        self.panel = match self.panel {
            Panel::Modules => Panel::Preview,
            Panel::Appearance => Panel::Modules,
            Panel::Presets => Panel::Appearance,
            Panel::Preview => Panel::Presets,
        };
    }

    // --- Module actions ---

    pub fn module_next(&mut self) {
        if self.mode == Mode::Normal {
            self.modules.next();
        }
    }

    pub fn module_prev(&mut self) {
        if self.mode == Mode::Normal {
            self.modules.previous();
        }
    }

    pub fn module_toggle(&mut self) {
        if self.mode == Mode::Normal {
            self.modules.toggle_selected();
            self.dirty = true;
        }
    }

    pub fn module_toggle_all(&mut self) {
        if self.mode == Mode::Normal {
            self.modules.toggle_all();
            self.dirty = true;
        }
    }

    pub fn module_move_up(&mut self) {
        if self.mode == Mode::Normal {
            self.modules.move_up();
            self.dirty = true;
        }
    }

    pub fn module_move_down(&mut self) {
        if self.mode == Mode::Normal {
            self.modules.move_down();
            self.dirty = true;
        }
    }

    // --- Logo path input ---

    // --- Logo type select flow ---

    pub fn open_logo_type_select(&mut self) {
        self.logo_type_choice = 0; // default to Image
        // Cache terminal capabilities once
        if self.cached_terminal_caps.is_none() {
            let caps = crate::logos::detect_terminal_capabilities();
            self.cached_terminal_caps = Some(crate::logos::terminal_caps_summary(&caps));
        }
        self.mode = Mode::LogoTypeSelect;
    }

    pub fn logo_type_next(&mut self) {
        self.logo_type_choice = (self.logo_type_choice + 1) % 2;
    }

    pub fn logo_type_prev(&mut self) {
        self.logo_type_choice = if self.logo_type_choice == 0 { 1 } else { 0 };
    }

    pub fn logo_type_confirm(&mut self) {
        // Proceed to path input based on selected type
        self.path_input = if self.config.logo_source.starts_with('/') || self.config.logo_source.starts_with('.') || self.config.logo_source.starts_with('~') {
            self.config.logo_source.clone()
        } else {
            String::new()
        };
        self.path_error = None;
        self.logo_ascii_validation = None;
        self.mode = Mode::LogoPathInput;
    }

    pub fn logo_type_cancel(&mut self) {
        self.mode = Mode::Normal;
    }

    pub fn path_input_char(&mut self, c: char) {
        self.path_input.push(c);
        self.path_error = None;
    }

    pub fn path_input_backspace(&mut self) {
        self.path_input.pop();
        self.path_error = None;
    }

    fn expand_and_validate_path(&self) -> Result<String, String> {
        let path = self.path_input.trim();
        if path.is_empty() {
            return Err("La ruta no puede estar vacía.".to_string());
        }
        let expanded = if path.starts_with('~') {
            match std::env::var("HOME") {
                Ok(home) => path.replacen('~', &home, 1),
                Err(_) => path.to_string(),
            }
        } else {
            path.to_string()
        };
        Ok(expanded)
    }

    pub fn logo_path_input_confirm(&mut self) {
        let expanded = match self.expand_and_validate_path() {
            Ok(p) => p,
            Err(e) => { self.path_error = Some(e); return; }
        };
        let expanded_path = std::path::Path::new(&expanded);
        if !expanded_path.exists() {
            self.path_error = Some(format!("Archivo no encontrado: {}", self.path_input.trim()));
            return;
        }
        if !expanded_path.is_file() {
            self.path_error = Some(format!("No es un archivo: {}", self.path_input.trim()));
            return;
        }

        // Check if we're in the type-select flow (logotipo type chosen)
        // If we came from LogoTypeSelect, validate based on type
        match self.logo_type_choice {
            0 => {
                // Image — validate format and terminal caps
                let validation = crate::logos::validate_image(expanded_path);
                if !validation.is_valid_format {
                    self.path_error = Some(validation.warnings.first().cloned().unwrap_or_else(|| "Formato no soportado. Usar PNG, JPG o SVG.".to_string()));
                    return;
                }
                let caps = crate::logos::detect_terminal_capabilities();
                if !caps.supports_kitty && !caps.supports_sixel {
                    self.path_error = Some("Tu terminal no soporta Sixel ni Kitty Graphics Protocol. El logo puede no mostrarse.".to_string());
                    // Non-fatal — still allow setting it
                }
                self.config.logo_source = self.path_input.trim().to_string();
                self.logo_index = LOGO_OPTIONS.len() - 1;
                self.dirty = true;
                self.mode = Mode::Normal;
                self.path_error = None;
            }
            1 => {
                // ASCII — validate and show preview
                match crate::logos::validate_ascii_art(expanded_path) {
                    Ok(validation) => {
                        self.logo_ascii_validation = Some(validation);
                        self.mode = Mode::LogoAsciiPreview;
                        self.path_error = None;
                    }
                    Err(e) => {
                        self.path_error = Some(e);
                    }
                }
            }
            _ => {
                // logo_type_choice is only 0 or 1 in practice
                unreachable!()
            }
        }
    }

    pub fn logo_path_input_cancel(&mut self) {
        self.mode = Mode::Normal;
        self.path_error = None;
        self.logo_ascii_validation = None;
    }

    // --- Logo ASCII preview ---

    pub fn logo_ascii_preview_confirm(&mut self) {
        self.config.logo_source = self.path_input.trim().to_string();
        self.logo_index = LOGO_OPTIONS.len() - 1;
        self.dirty = true;
        self.mode = Mode::Normal;
        self.path_error = None;
        self.logo_ascii_validation = None;
    }

    pub fn logo_ascii_preview_cancel(&mut self) {
        // Go back to path input for correction
        self.logo_ascii_validation = None;
        self.mode = Mode::LogoPathInput;
    }

    // --- Logo web search ---

    pub fn logo_open_search(&mut self) {
        self.logo_search_query = String::new();
        self.logo_search_results = vec![];
        self.logo_selected_result = 0;
        self.logo_search_error = None;
        self.logo_downloading = false;
        self.mode = Mode::LogoWebSearch;
    }

    pub fn logo_search_char(&mut self, c: char) {
        if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
            self.logo_search_query.push(c);
        }
    }

    pub fn logo_search_backspace(&mut self) {
        self.logo_search_query.pop();
    }

    pub fn logo_search_execute(&mut self) {
        let query = self.logo_search_query.trim().to_string();
        if query.is_empty() {
            return;
        }
        self.logo_downloading = true;
        self.logo_search_error = None;
        match crate::logos::search_logos(&query) {
            Ok(results) => {
                self.logo_search_results = results;
                self.logo_selected_result = 0;
                if self.logo_search_results.is_empty() {
                    self.logo_search_error = Some("Sin resultados. Probá otro término de búsqueda.".to_string());
                }
            }
            Err(e) => {
                self.logo_search_error = Some(e);
            }
        }
        self.logo_downloading = false;
    }

    pub fn logo_search_next(&mut self) {
        if !self.logo_search_results.is_empty() {
            self.logo_selected_result = (self.logo_selected_result + 1).min(self.logo_search_results.len() - 1);
        }
    }

    pub fn logo_search_prev(&mut self) {
        self.logo_selected_result = self.logo_selected_result.saturating_sub(1);
    }

    pub fn logo_search_download(&mut self) {
        if self.logo_search_results.is_empty() {
            return;
        }
        if self.logo_selected_result >= self.logo_search_results.len() {
            return;
        }
        let result = &self.logo_search_results[self.logo_selected_result];
        self.logo_downloading = true;
        self.logo_search_error = None;
        match crate::logos::download_logo(&result.download_url) {
            Ok(local_path) => {
                self.config.logo_source = local_path;
                self.logo_index = LOGO_OPTIONS.len() - 1;
                self.dirty = true;
                self.mode = Mode::Normal;
                self.logo_downloading = false;
                self.logo_ascii_validation = None;
            }
            Err(e) => {
                self.logo_search_error = Some(e);
                self.logo_downloading = false;
            }
        }
    }

    pub fn logo_search_cancel(&mut self) {
        self.mode = Mode::LogoPathInput;
    }

    // --- Appearance actions ---

    pub fn appearance_fields(&self) -> usize {
        6 // Logo, Separator, PaddingLeft, PaddingRight, KeyColor, ValueColor
    }

    pub fn appearance_next(&mut self) {
        let count = self.appearance_fields();
        self.appearance_selected = (self.appearance_selected + 1) % count;
    }

    pub fn appearance_prev(&mut self) {
        let count = self.appearance_fields();
        self.appearance_selected = if self.appearance_selected == 0 {
            count - 1
        } else {
            self.appearance_selected - 1
        };
    }

    pub fn appearance_increment(&mut self) {
        match self.current_appearance_field() {
            AppearanceField::Logo => {
                let next = (self.logo_index + 1) % LOGO_OPTIONS.len();
                self.logo_index = next;
                let option = LOGO_OPTIONS[next];
                if is_custom_logo_option(option) {
                    // Open the type select dialog (Image vs ASCII)
                    self.open_logo_type_select();
                } else {
                    self.config.logo_source = option.to_string();
                    self.dirty = true;
                }
            }
            AppearanceField::Separator => {
                self.separator_index = (self.separator_index + 1) % SEPARATOR_OPTIONS.len();
                self.config.separator = SEPARATOR_OPTIONS[self.separator_index].to_string();
                self.dirty = true;
            }
            AppearanceField::PaddingLeft if self.config.padding_left < 10 => {
                self.config.padding_left += 1;
                self.dirty = true;
            }
            AppearanceField::PaddingLeft => {}
            AppearanceField::PaddingRight if self.config.padding_right < 10 => {
                self.config.padding_right += 1;
                self.dirty = true;
            }
            AppearanceField::PaddingRight => {}
            AppearanceField::GlobalKeyColor => {
                let current = crate::colors::color_name_to_index(&self.config.global_key_color);
                self.color_picker.open("global_key", current);
                self.mode = Mode::ColorPicker;
            }
            AppearanceField::GlobalValueColor => {
                let current = crate::colors::color_name_to_index(&self.config.global_value_color);
                self.color_picker.open("global_val", current);
                self.mode = Mode::ColorPicker;
            }
        }
    }

    pub fn appearance_decrement(&mut self) {
        match self.current_appearance_field() {
            AppearanceField::PaddingLeft if self.config.padding_left > 0 => {
                self.config.padding_left -= 1;
                self.dirty = true;
            }
            AppearanceField::PaddingLeft => {}
            AppearanceField::PaddingRight if self.config.padding_right > 0 => {
                self.config.padding_right -= 1;
                self.dirty = true;
            }
            AppearanceField::PaddingRight => {}
            _ => {}
        }
    }

    pub fn current_appearance_field(&self) -> AppearanceField {
        match self.appearance_selected {
            0 => AppearanceField::Logo,
            1 => AppearanceField::Separator,
            2 => AppearanceField::PaddingLeft,
            3 => AppearanceField::PaddingRight,
            4 => AppearanceField::GlobalKeyColor,
            5 => AppearanceField::GlobalValueColor,
            _ => AppearanceField::Logo,
        }
    }

    // --- Module color editing ---

    pub fn edit_selected_module_key_color(&mut self) {
        if let Some(module) = self.modules.items.get(self.modules.selected) {
            let color_idx = crate::colors::color_name_to_index(&module.color_key);
            self.color_picker.open("module_key", color_idx);
            self.editing_module_color_key = true;
            self.mode = Mode::ColorPicker;
        }
    }

    pub fn edit_selected_module_value_color(&mut self) {
        if let Some(module) = self.modules.items.get(self.modules.selected) {
            let color_idx = crate::colors::color_name_to_index(&module.color_value);
            self.color_picker.open("module_val", color_idx);
            self.editing_module_color_key = false;
            self.mode = Mode::ColorPicker;
        }
    }

    pub fn edit_selected_module_alignment(&mut self) {
        if let Some(module) = self.modules.items.get_mut(self.modules.selected) {
            module.alignment = match module.alignment {
                Alignment::Left => Alignment::Center,
                Alignment::Center => Alignment::Right,
                Alignment::Right => Alignment::Left,
            };
            self.dirty = true;
        }
    }

    // --- Color picker actions ---

    pub fn color_picker_move(&mut self, dx: i8, dy: i8) {
        self.color_picker.move_cursor(dx, dy);
        // Set pending color for live preview update
        let color_value = crate::colors::color_index_to_value(self.color_picker.selected_index);
        self.preview_pending_color = Some((self.color_picker.target.clone(), color_value));
        self.dirty = true;
    }

    pub fn color_picker_confirm(&mut self) {
        let color_idx = self.color_picker.confirm();
        let color_value = crate::colors::color_index_to_value(color_idx);
        let target = self.color_picker.target.clone();
        self.apply_color(&target, &color_value, color_idx);
        self.preview_pending_color = None;
        self.mode = Mode::Normal;
    }

    pub fn color_picker_cancel(&mut self) {
        self.color_picker.cancel();
        self.preview_pending_color = None;
        self.mode = Mode::Normal;
    }

    fn apply_color(&mut self, target: &str, color_name: &str, _color_idx: u8) {
        let cn = color_name.to_string();
        match target {
            "global_key" => {
                self.config.global_key_color = cn;
                self.dirty = true;
            }
            "global_val" => {
                self.config.global_value_color = cn;
                self.dirty = true;
            }
            t if t.starts_with("module_key") => {
                if let Some(module) = self.modules.items.get_mut(self.modules.selected) {
                    module.color_key = cn;
                    self.dirty = true;
                }
            }
            t if t.starts_with("module_val") => {
                if let Some(module) = self.modules.items.get_mut(self.modules.selected) {
                    module.color_value = cn;
                    self.dirty = true;
                }
            }
            _ => {}
        }
    }

    // --- Exit actions ---

    pub fn request_exit(&mut self) {
        if self.dirty {
            self.mode = Mode::ExitConfirm;
        } else {
            self.exiting = true;
        }
    }

    pub fn confirm_exit(&mut self) -> bool {
        self.mode = Mode::Normal;
        true // signal to exit
    }

    pub fn cancel_exit(&mut self) {
        self.mode = Mode::Normal;
    }

    // --- Preset actions ---

    pub fn open_preset_save(&mut self) {
        self.mode = Mode::PresetSave;
        self.preset_panel.open_save_dialog();
    }

    pub fn preset_save(&mut self) {
        let name = self.preset_panel.save_name.clone();
        if !name.is_empty() {
            let config_json = self.build_preview_json();
            self.preset_store.add(&name, &config_json);
            self.preset_panel.message = Some(format!("Preset '{}' guardado.", name));
        }
        self.preset_panel.close_save_dialog();
        self.mode = Mode::Normal;
    }

    pub fn preset_save_char(&mut self, c: char) {
        self.preset_panel.save_name.push(c);
    }

    pub fn preset_save_backspace(&mut self) {
        self.preset_panel.save_name.pop();
    }

    pub fn preset_cancel_save(&mut self) {
        self.preset_panel.close_save_dialog();
        self.mode = Mode::Normal;
    }

    pub fn preset_load(&mut self, index: usize) {
        if let Some(preset) = self.preset_store.get(index) {
            let config_json = &preset.config;
            // Reload modules from preset
            if let Some(modules) = config_json.get("modules").and_then(|v| v.as_array()) {
                let names: Vec<String> = modules.iter().filter_map(|m| {
                    match m {
                        serde_json::Value::String(s) => Some(s.clone()),
                        serde_json::Value::Object(obj) => {
                            obj.get("type").and_then(|v| v.as_str()).map(|s| s.to_string())
                        }
                        _ => None,
                    }
                }).collect();
                let mc: Vec<ModuleColor> = modules.iter().filter_map(|m| {
                    if let serde_json::Value::Object(obj) = m {
                        let type_ = obj.get("type")?.as_str()?;
                        let key = obj.get("keyColor").and_then(|v| v.as_str()).unwrap_or("");
                        let value = obj.get("valueColor").and_then(|v| v.as_str()).unwrap_or("");
                        Some(ModuleColor {
                            module: type_.to_string(),
                            key: key.to_string(),
                            value: value.to_string(),
                        })
                    } else {
                        None
                    }
                }).collect();
                self.modules = ModuleList::from_config(&names, &mc);
                self.module_colors = mc;
            }
            // Update display settings from preset
            if let Some(display) = config_json.get("display") {
                if let Some(sep) = display.get("separator").and_then(|v| v.as_str()) {
                    self.config.separator = sep.to_string();
                    self.separator_index = SEPARATOR_OPTIONS.iter().position(|s| *s == sep).unwrap_or(0);
                }
                if let Some(color) = display.get("color") {
                    if let Some(keys) = color.get("keys").and_then(|v| v.as_str()) {
                        self.config.global_key_color = keys.to_string();
                    }
                    if let Some(values) = color.get("values").and_then(|v| v.as_str()) {
                        self.config.global_value_color = values.to_string();
                    }
                }
            }
            self.dirty = true;
            self.preset_panel.message = Some(format!("Preset '{}' cargado.", preset.name));
        }
    }

    pub fn preset_delete(&mut self, index: usize) {
        self.preset_store.delete(index);
        self.preset_panel.message = Some("Preset eliminado.".to_string());
    }

    pub fn preset_random(&mut self) {
        let preset_name = self.preset_store.get_random()
            .map(|p| p.name.clone());
        if let Some(ref name) = preset_name {
            if let Some(i) = self.preset_store.presets.iter().position(|p| p.name == *name) {
                self.preset_load(i);
            }
            self.preset_panel.message = Some(format!("Preset aleatorio: '{}'", name));
        } else {
            self.preset_panel.message = Some("No hay presets guardados.".to_string());
        }
    }

    // --- Preset diff ---

    pub fn preset_show_diff(&mut self, index: usize) {
        if index >= self.preset_store.presets.len() {
            return;
        }
        self.preset_diff_index = index;
        let preset = &self.preset_store.presets[index];
        let current_names: Vec<String> = self.modules.enabled_names();
        self.preset_panel.compute_diff(preset, &current_names);
        self.mode = Mode::PresetDiff;
    }

    pub fn preset_diff_confirm(&mut self) {
        let index = self.preset_diff_index;
        self.preset_panel.show_diff = false;
        self.preset_load(index);
        self.mode = Mode::Normal;
    }

    pub fn preset_diff_cancel(&mut self) {
        self.preset_panel.show_diff = false;
        self.mode = Mode::Normal;
    }

    // --- Preset export/import ---

    pub fn open_preset_export(&mut self) {
        if self.preset_store.presets.is_empty() {
            self.preset_panel.message = Some("No hay presets para exportar.".to_string());
            return;
        }
        self.preset_export_index = self.preset_panel.selected.min(self.preset_store.presets.len() - 1);
        self.path_input = String::new();
        self.path_error = None;
        self.mode = Mode::PresetExportPath;
    }

    pub fn preset_export_confirm(&mut self) {
        let expanded = match self.expand_and_validate_path() {
            Ok(p) => p,
            Err(e) => { self.path_error = Some(e); return; }
        };
        let export_path = std::path::PathBuf::from(&expanded);
        let preset_name = &self.preset_store.presets[self.preset_export_index].name;
        match self.preset_store.export_to_file(self.preset_export_index, &export_path) {
            Ok(_) => {
                self.preset_panel.message = Some(format!("Preset '{}' exportado a {}", preset_name, expanded));
                self.mode = Mode::Normal;
                self.path_error = None;
            }
            Err(e) => {
                self.path_error = Some(format!("Error al exportar: {}", e));
            }
        }
    }

    pub fn preset_export_cancel(&mut self) {
        self.mode = Mode::Normal;
        self.path_error = None;
    }

    pub fn open_preset_import(&mut self) {
        self.path_input = String::new();
        self.path_error = None;
        self.preset_import_name = String::new();
        self.preset_import_name_editing = false;
        self.mode = Mode::PresetImportPath;
    }

    pub fn preset_import_path_confirm(&mut self) {
        let expanded = match self.expand_and_validate_path() {
            Ok(p) => p,
            Err(e) => { self.path_error = Some(e); return; }
        };
        let import_path = std::path::PathBuf::from(&expanded);
        if !import_path.exists() {
            self.path_error = Some(format!("Archivo no encontrado: {}", self.path_input.trim()));
            return;
        }
        if !import_path.is_file() {
            self.path_error = Some(format!("No es un archivo: {}", self.path_input.trim()));
            return;
        }
        // Read the file to validate it's valid JSON
        match std::fs::read_to_string(&import_path) {
            Ok(content) => {
                if serde_json::from_str::<serde_json::Value>(&content).is_err() {
                    self.path_error = Some("El archivo no contiene JSON válido.".to_string());
                    return;
                }
                // Store validated path for use in name confirmation
                self.preset_import_validated_path = expanded.clone();
                // Switch to name input mode
                let name = std::path::Path::new(&expanded)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("imported")
                    .to_string();
                self.preset_import_name = name;
                self.preset_import_name_editing = true;
                self.path_error = None;
            }
            Err(e) => {
                self.path_error = Some(format!("No se puede leer: {}", e));
            }
        }
    }

    pub fn preset_import_name_char(&mut self, c: char) {
        self.preset_import_name.push(c);
    }

    pub fn preset_import_name_backspace(&mut self) {
        self.preset_import_name.pop();
    }

    pub fn preset_import_name_confirm(&mut self) {
        let name = self.preset_import_name.trim();
        if name.is_empty() {
            return;
        }
        // Use the stored validated path from the first step
        if self.preset_import_validated_path.is_empty() {
            self.path_error = Some("Error interno: no hay ruta validada.".to_string());
            return;
        }
        let import_path = std::path::PathBuf::from(&self.preset_import_validated_path);
        match self.preset_store.import_from_file(name, &import_path) {
            Ok(_) => {
                self.preset_panel.message = Some(format!("Preset '{}' importado.", name));
                self.mode = Mode::Normal;
                self.path_error = None;
            }
            Err(e) => {
                self.path_error = Some(format!("Error al importar: {}", e));
            }
        }
    }

    pub fn preset_import_cancel(&mut self) {
        self.mode = Mode::Normal;
        self.path_error = None;
    }

    // --- Save ---

    pub fn save(&mut self) -> anyhow::Result<()> {
        let enabled = self.modules.enabled_names();
        let colors = self.modules.to_colors();
        self.config.save(&enabled, &colors)?;
        self.dirty = false;
        Ok(())
    }

    // --- Preview ---

    pub fn build_preview_json(&self) -> serde_json::Value {
        let enabled = self.modules.enabled_names();
        let mut colors = self.modules.to_colors();

        // Apply pending color preview override (from live color picker navigation)
        if let Some((ref target, ref color_value)) = self.preview_pending_color {
            match target.as_str() {
                "module_key" => {
                    let module_name = self.modules.items[self.modules.selected].name.clone();
                    colors.retain(|c| !c.module.eq_ignore_ascii_case(&module_name));
                    colors.push(ModuleColor {
                        module: module_name,
                        key: color_value.clone(),
                        value: String::new(),
                    });
                }
                "module_val" => {
                    let module_name = self.modules.items[self.modules.selected].name.clone();
                    colors.retain(|c| !c.module.eq_ignore_ascii_case(&module_name));
                    colors.push(ModuleColor {
                        module: module_name,
                        key: String::new(),
                        value: color_value.clone(),
                    });
                }
                _ => {}
            }
        }

        let mut json = self.config.build_json(&enabled, &colors);

        // Apply global color overrides directly in the JSON output
        if let Some((ref target, ref color_value)) = self.preview_pending_color {
            match target.as_str() {
                "global_key" | "global_val" => {
                    // Ensure display.color exists
                    if json.get("display").is_none() {
                        json["display"] = serde_json::json!({});
                    }
                    if json["display"].get("color").is_none() {
                        json["display"]["color"] = serde_json::json!({});
                    }
                    let display = json.get_mut("display").unwrap();
                    let color = display.get_mut("color").unwrap();
                    let key = if target.as_str() == "global_key" {
                        "keys"
                    } else {
                        "values"
                    };
                    color[key] = serde_json::Value::String(color_value.clone());
                }
                _ => {}
            }
        }

        json
    }

    pub fn update_preview(&mut self) {
        let json = self.build_preview_json();
        let json_str = match serde_json::to_string_pretty(&json) {
            Ok(s) => s,
            Err(e) => {
                self.preview_output = format!("Error: {}", e);
                self.preview_error = Some(e.to_string());
                return;
            }
        };
        match crate::preview::generate_preview(&json_str) {
            Ok(output) => {
                self.preview_output = output;
                self.preview_error = None;
            }
            Err(e) => {
                self.preview_output = format!("Error: {}", e);
                self.preview_error = Some(e.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_app_with_path(path: &str) -> App {
        let mut app = App::new().expect("App should initialize for tests");
        app.path_input = path.to_string();
        app
    }

    #[test]
    fn test_expand_validate_normal_path() {
        let app = make_app_with_path("/home/user/logo.txt");
        let result = app.expand_and_validate_path();
        assert_eq!(result.unwrap(), "/home/user/logo.txt");
    }

    #[test]
    fn test_expand_validate_empty_returns_err() {
        let app = make_app_with_path("");
        let result = app.expand_and_validate_path();
        assert!(result.is_err());
    }

    #[test]
    fn test_expand_validate_whitespace_returns_err() {
        let app = make_app_with_path("  ");
        let result = app.expand_and_validate_path();
        assert!(result.is_err());
    }

    #[test]
    fn test_expand_validate_tilde() {
        let home = std::env::var("HOME").unwrap_or_else(|_| "/home/user".to_string());
        let app = make_app_with_path("~/logo.txt");
        let result = app.expand_and_validate_path();
        assert_eq!(result.unwrap(), format!("{}/logo.txt", home));
    }

    #[test]
    fn test_expand_validate_relative() {
        let app = make_app_with_path("./logo.txt");
        let result = app.expand_and_validate_path();
        assert_eq!(result.unwrap(), "./logo.txt");
    }
}
