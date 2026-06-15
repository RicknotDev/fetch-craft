use std::path::Path;
use std::fs;

/// Detect terminal image protocol support
pub struct TerminalCaps {
    pub supports_kitty: bool,
    pub supports_sixel: bool,
}

pub fn detect_terminal_capabilities() -> TerminalCaps {
    let term = std::env::var("TERM").unwrap_or_default();
    let kitty = term.contains("kitty")
        || std::env::var("KITTY_WINDOW_ID").is_ok()
        || std::process::Command::new("kitten")
            .arg("icat")
            .arg("--version")
            .output()
            .is_ok();

    let sixel = term.contains("sixel")
        || term.contains("mlterm")
        || term.contains("contour")
        || std::process::Command::new("chafa")
            .arg("--version")
            .output()
            .is_ok();

    TerminalCaps {
        supports_kitty: kitty,
        supports_sixel: sixel,
    }
}

pub fn terminal_caps_summary(caps: &TerminalCaps) -> String {
    let mut parts = vec![];
    if caps.supports_kitty {
        parts.push("Kitty ✓");
    } else {
        parts.push("Kitty ✗");
    }
    if caps.supports_sixel {
        parts.push("Sixel ✓");
    } else {
        parts.push("Sixel ✗");
    }
    parts.join("  ")
}

/// Validate an ASCII art file and return content + issues
pub struct AsciiValidation {
    pub content: String,
    pub lines: Vec<String>,
    pub max_width: usize,
    pub line_count: usize,
    pub warnings: Vec<String>,
}

pub fn validate_ascii_art(path: &Path) -> Result<AsciiValidation, String> {
    if !path.exists() {
        return Err("Archivo no encontrado.".to_string());
    }
    if !path.is_file() {
        return Err("No es un archivo.".to_string());
    }

    let raw = fs::read_to_string(path).map_err(|e| format!("No se puede leer: {}", e))?;

    let lines: Vec<String> = raw.lines().map(|l| l.to_string()).collect();
    let line_count = lines.len();
    let max_width = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    let mut warnings = vec![];

    // Recommended max width for fastfetch layout
    if max_width > 40 {
        warnings.push(format!(
            "Ancho {} chars — se recomienda máximo 40 para no romper el layout.",
            max_width
        ));
    }

    // Recommended line count
    if line_count > 20 {
        warnings.push(format!(
            "Alto {} líneas — se recomienda entre 10 y 20 líneas.",
            line_count
        ));
    } else if line_count < 5 {
        warnings.push(format!(
            "Solo {} líneas — puede verse muy pequeño.",
            line_count
        ));
    }

    // Check for extremely long lines (terminal width issues)
    if max_width > 80 {
        warnings.push(format!(
            "Línea más larga: {} chars. Puede causar wrapping en la terminal.",
            max_width
        ));
    }

    Ok(AsciiValidation {
        content: raw,
        lines,
        max_width,
        line_count,
        warnings,
    })
}

/// Validate an image file for use as a fastfetch logo
pub struct ImageValidation {
    pub is_valid_format: bool,
    pub warnings: Vec<String>,
}

pub fn validate_image(path: &Path) -> ImageValidation {
    let ext = path.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    let is_valid_format = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "svg");
    let mut warnings = vec![];

    if !is_valid_format {
        warnings.push(format!(
            "Formato .{} no soportado. Usar PNG, JPG o SVG.",
            ext
        ));
    }

    // Try to get dimensions via image crate if available,
    // otherwise use filesize heuristic
    let file_size = fs::metadata(path).ok().map(|m| m.len()).unwrap_or(0);
    if is_valid_format && file_size > 10 * 1024 * 1024 {
        warnings.push(format!(
            "Archivo muy grande ({:.1} MB). Se recomienda < 5 MB.",
            file_size as f64 / 1_048_576.0
        ));
    }

    ImageValidation {
        is_valid_format,
        warnings,
    }
}

/// Search GitHub for fastfetch logo files
pub fn search_logos(query: &str) -> Result<Vec<LogoSearchResult>, String> {
    let url = format!(
        "https://api.github.com/search/code?q={}+repo:fastfetch-cli/fastfetch+path:logos&per_page=10",
        urlencoding(query)
    );

    let resp = ureq::get(&url)
        .set("User-Agent", "fetch-craft/0.1.0")
        .set("Accept", "application/vnd.github.v3+json")
        .call()
        .map_err(|e| format!("Error de conexión: {}", e))?;

    let body = resp.into_string().map_err(|e| format!("Error leyendo respuesta: {}", e))?;
    let json: serde_json::Value = serde_json::from_str(&body)
        .map_err(|e| format!("Error parseando respuesta: {}", e))?;

    let items = json["items"].as_array().ok_or("Sin resultados.")?;

    let results: Vec<LogoSearchResult> = items.iter().filter_map(|item| {
        let name = item["name"].as_str()?.to_string();
        let path = item["path"].as_str()?.to_string();
        let repo = item["repository"]["full_name"].as_str().unwrap_or("fastfetch-cli/fastfetch");
        Some(LogoSearchResult {
            name,
            download_url: format!("https://raw.githubusercontent.com/{}/dev/{}", repo, path),
        })
    }).collect();

    Ok(results)
}

fn urlencoding(s: &str) -> String {
    // Simple URL encoding for the search query
    s.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
            ' ' => "+".to_string(),
            other => format!("%{:02X}", other as u8),
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct LogoSearchResult {
    pub name: String,
    pub download_url: String,
}

/// Download a logo from a URL and save to temp dir, return the local path
pub fn download_logo(url: &str) -> Result<String, String> {
    let resp = ureq::get(url)
        .set("User-Agent", "fetch-craft/0.1.0")
        .call()
        .map_err(|e| format!("Error de descarga: {}", e))?;

    let bytes = resp.into_string()
        .map_err(|e| format!("Error leyendo datos: {}", e))?
        .into_bytes();

    // Extract filename from URL
    let filename = url.rsplit('/').next().unwrap_or("logo.txt");
    let temp_path = std::env::temp_dir().join("fetch-craft-downloads");
    fs::create_dir_all(&temp_path).map_err(|e| format!("Error creando temp: {}", e))?;
    let filepath = temp_path.join(filename);

    fs::write(&filepath, &bytes).map_err(|e| format!("Error escribiendo archivo: {}", e))?;

    Ok(filepath.to_string_lossy().into_owned())
}

/// Generate a preview string for an ASCII art (first N lines)
pub fn ascii_preview(lines: &[String], max_lines: usize) -> String {
    lines
        .iter()
        .take(max_lines)
        .map(|l| l.to_string())
        .collect::<Vec<_>>()
        .join("\n")
}
