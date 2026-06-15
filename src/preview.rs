use anyhow::{Context, Result};
use std::fs;
use std::process::Command;


/// Check if fastfetch is installed by running --version
pub fn check_fastfetch_installed() -> bool {
    Command::new("fastfetch")
        .arg("--version")
        .output()
        .is_ok()
}

/// Generate fastfetch preview from a JSON config string
pub fn generate_preview(config_json: &str) -> Result<String> {
    if !check_fastfetch_installed() {
        return Ok("fastfetch no está instalado. Instala fastfetch >= 2.0 para ver el preview.\n".to_string());
    }

    let temp_path = write_temp_config(config_json)?;

    let output = Command::new("fastfetch")
        .arg("--config")
        .arg(&temp_path)
        .arg("--pipe")
        .arg("false")
        .output()
        .context("Error ejecutando fastfetch")?;

    // Kill fastfetch if it takes too long (defensive timeout)
    // Note: Command::output() blocks the current thread, so if
    // fastfetch hangs, the TUI will freeze. A future improvement
    // would be to spawn a child process with a timeout.


    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!("fastfetch stderr: {}", stderr);
        return Ok(format!("fastfetch falló: {}\n", stderr.trim()));
    }

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    Ok(stdout)
}

fn write_temp_config(config_json: &str) -> Result<String> {
    let path = std::env::temp_dir().join("fetch_craft_preview.json");
    fs::write(&path, config_json).context("No se pudo escribir el config temporal para preview")?;
    Ok(path.to_string_lossy().into_owned())
}


