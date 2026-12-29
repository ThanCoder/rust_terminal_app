use std::process::Command;

use console::style;
use dialoguer::{Input, theme::ColorfulTheme};

use crate::app::adb::AdbContext;

// --------------------------------------------------
// File Information
// --------------------------------------------------

pub fn show_file_information(context: &AdbContext) {
    println!("\n{}", style("FILE INFORMATION").cyan().bold());

    let path = Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("File / Directory Path")
        .default("/sdcard".to_string())
        .interact_text()
        .unwrap_or_default();

    if path.trim().is_empty() {
        return;
    }

    let path = normalize_path(&path);

    let command = format!("stat {} 2>/dev/null", shell_quote(&path));

    match adb_shell(context, &command) {
        Ok(output) if !output.trim().is_empty() => {
            println!();

            println!(
                "{}",
                style("╔══════════════════════════════════════╗").cyan()
            );
            println!(
                "{}",
                style("║           FILE INFORMATION           ║")
                    .cyan()
                    .bold()
            );
            println!(
                "{}",
                style("╚══════════════════════════════════════╝").cyan()
            );

            println!("Path:\n{}", style(&path).green());

            for line in output.lines() {
                println!("{line}");
            }
        }
        Ok(_) => {
            println!("{}", style("File not found or inaccessible!").yellow());
        }
        Err(error) => {
            show_error(&error);
        }
    }

    pause();
}

// --------------------------------------------------
// Storage Information
// --------------------------------------------------

pub fn show_storage_information(context: &AdbContext) {
    println!("\n{}", style("STORAGE INFORMATION").cyan().bold());

    let output = adb_shell(context, "df -h");

    match output {
        Ok(output) => {
            println!();

            println!(
                "{}",
                style("╔══════════════════════════════════════════════════════════════════╗")
                    .cyan()
            );
            println!(
                "{}",
                style("║                      STORAGE INFORMATION                        ║")
                    .cyan()
                    .bold()
            );
            println!(
                "{}",
                style("╚══════════════════════════════════════════════════════════════════╝")
                    .cyan()
            );

            println!(
                "{:<30} {:>10} {:>10} {:>10} {:>8}",
                "Filesystem", "Size", "Used", "Available", "Use%"
            );

            println!("{}", style("─".repeat(75)).dim());

            for line in output.lines().skip(1) {
                let parts: Vec<&str> = line.split_whitespace().collect();

                if parts.len() < 6 {
                    continue;
                }

                let filesystem = parts[0];
                let size = parts[1];
                let used = parts[2];
                let available = parts[3];
                let usage = parts[4];
                let mount = parts[5..].join(" ");

                // Ignore virtual/system pseudo filesystems.
                if filesystem.starts_with("tmpfs") || filesystem.starts_with("devtmpfs") {
                    continue;
                }

                println!(
                    "{:<30} {:>10} {:>10} {:>10} {:>8}",
                    truncate(filesystem, 29),
                    size,
                    used,
                    available,
                    usage
                );

                println!("  {} {}", style("Mounted at:").dim(), style(mount).yellow());
            }
        }
        Err(error) => show_error(&error),
    }

    pause();
}

// --------------------------------------------------
// ADB Helper
// --------------------------------------------------

fn adb_shell(context: &AdbContext, command: &str) -> Result<String, String> {
    let output = Command::new("adb")
        .args(["-s", &context.serial, "shell", command])
        .output()
        .map_err(|e| format!("ADB execution failed: {e}"))?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr).trim().to_string();

        return Err(if error.is_empty() {
            "ADB command failed.".to_string()
        } else {
            error
        });
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

// --------------------------------------------------
// Helpers
// --------------------------------------------------

fn normalize_path(path: &str) -> String {
    let path = path.trim();

    if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        format!(
            "{}...",
            value
                .chars()
                .take(max.saturating_sub(3))
                .collect::<String>()
        )
    }
}

fn show_error(error: &str) {
    eprintln!("{} {}", style("Error:").red().bold(), error);
}

fn pause() {
    let _ = Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("Press Enter to continue")
        .allow_empty(true)
        .interact_text();
}
