use std::process::Command;

use console::style;
use dialoguer::{Confirm, theme::ColorfulTheme};

use crate::app::adb::AdbContext;

// ─────────────────────────────────────
// ADB Executor
// ─────────────────────────────────────

fn adb_shell(context: &AdbContext, args: &[&str]) -> Result<String, String> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(&context.serial)
        .arg("shell")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

// ─────────────────────────────────────
// Format Size
// ─────────────────────────────────────

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    const TB: f64 = GB * 1024.0;

    let size = bytes as f64;

    if size >= TB {
        format!("{:.2} TB", size / TB)
    } else if size >= GB {
        format!("{:.2} GB", size / GB)
    } else if size >= MB {
        format!("{:.2} MB", size / MB)
    } else if size >= KB {
        format!("{:.2} KB", size / KB)
    } else {
        format!("{bytes} B")
    }
}

// ─────────────────────────────────────
// System Cache Trim
// ─────────────────────────────────────

pub fn trim_system_cache(context: &AdbContext) {
    println!();

    println!("{}", style("ANDROID SYSTEM CACHE TRIM").cyan().bold());

    println!("Device: {}", style(&context.serial).green());

    println!();

    println!(
        "{}",
        style("This asks Android to trim reclaimable cache.").yellow()
    );

    println!(
        "{}",
        style("Android decides how much cache can be removed.").yellow()
    );

    println!();

    let confirmed = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Continue with system cache trim?")
        .default(false)
        .interact()
        .unwrap_or(false);

    if !confirmed {
        println!("{}", style("Cancelled.").yellow());
        return;
    }

    println!();

    println!("{}", style("Requesting Android cache trim...").cyan());

    // pm trim-caches requests Android to free cache
    // until the specified amount of free space is available.
    // This is NOT an amount of cache to delete.
    let output = adb_shell(context, &["pm", "trim-caches", "1G"]);

    match output {
        Ok(result) => {
            println!("{}", style("Cache trim command completed.").green().bold());

            if !result.is_empty() {
                println!("{result}");
            }
        }

        Err(error) => {
            println!("{}", style("Cache trim request failed.").red().bold());

            println!("{error}");
        }
    }
}

// ─────────────────────────────────────
// Storage Information
// ─────────────────────────────────────

pub fn show_storage_information(context: &AdbContext) {
    println!();

    println!("{}", style("DEVICE STORAGE INFORMATION").cyan().bold());

    println!("Device: {}", style(&context.serial).green());

    println!();

    let output = adb_shell(context, &["df", "-k"]);

    let output = match output {
        Ok(output) => output,
        Err(error) => {
            println!("{}", style("Failed to retrieve storage information.").red());

            println!("{error}");
            return;
        }
    };

    let mut found = false;

    println!(
        "{:<12} {:>12} {:>12} {:>12} {:>7}",
        "Filesystem", "Total", "Used", "Free", "Use%"
    );

    println!("{}", "-".repeat(62));

    for line in output.lines().skip(1) {
        let columns: Vec<&str> = line.split_whitespace().collect();

        if columns.len() < 6 {
            continue;
        }

        let filesystem = columns[0];

        let total = match columns[1].parse::<u64>() {
            Ok(value) => value,
            Err(_) => continue,
        };

        let used = match columns[2].parse::<u64>() {
            Ok(value) => value,
            Err(_) => continue,
        };

        let available = match columns[3].parse::<u64>() {
            Ok(value) => value,
            Err(_) => continue,
        };

        let usage = columns[4];

        let mount = columns[5];

        // Display only useful storage partitions.
        let important = [
            "/data",
            "/storage/emulated",
            "/sdcard",
            "/system",
            "/vendor",
        ];

        if !important.iter().any(|item| mount == *item) {
            continue;
        }

        found = true;

        println!(
            "{:<12} {:>12} {:>12} {:>12} {:>7}",
            truncate(filesystem, 12),
            format_size(total * 1024),
            format_size(used * 1024),
            format_size(available * 1024),
            usage,
        );

        println!("  {} {}", style("Mount:").dim(), style(mount).cyan());
    }

    println!("{}", "-".repeat(62));

    if !found {
        println!(
            "{}",
            style("No matching storage partitions found.").yellow()
        );
    }

    // Additional storage information
    show_storage_summary(&output);
}

// ─────────────────────────────────────
// Storage Summary
// ─────────────────────────────────────

fn show_storage_summary(output: &str) {
    let mut total_capacity = 0u64;
    let mut total_used = 0u64;
    let mut total_available = 0u64;

    for line in output.lines().skip(1) {
        let columns: Vec<&str> = line.split_whitespace().collect();

        if columns.len() < 6 {
            continue;
        }

        let mount = columns[5];

        if mount != "/data" {
            continue;
        }

        let Ok(total) = columns[1].parse::<u64>() else {
            continue;
        };

        let Ok(used) = columns[2].parse::<u64>() else {
            continue;
        };

        let Ok(available) = columns[3].parse::<u64>() else {
            continue;
        };

        total_capacity = total.saturating_mul(1024);
        total_used = used.saturating_mul(1024);
        total_available = available.saturating_mul(1024);

        break;
    }

    if total_capacity == 0 {
        return;
    }

    println!();

    println!("{}", style("INTERNAL STORAGE SUMMARY").cyan().bold());

    println!("Total Capacity : {}", format_size(total_capacity));

    println!(
        "Used Space     : {}",
        style(format_size(total_used)).yellow()
    );

    println!(
        "Available      : {}",
        style(format_size(total_available)).green()
    );

    let percentage = (total_used as f64 / total_capacity as f64) * 100.0;

    println!("Usage          : {:.1}%", percentage);

    println!();

    if percentage >= 90.0 {
        println!("{}", style("Warning: Storage is almost full!").red().bold());
    } else if percentage >= 75.0 {
        println!("{}", style("Storage usage is getting high.").yellow());
    } else {
        println!("{}", style("Storage condition looks good.").green());
    }
}

// ─────────────────────────────────────
// Helpers
// ─────────────────────────────────────

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        value.to_string()
    } else {
        format!("{}...", value.chars().take(max - 3).collect::<String>())
    }
}
