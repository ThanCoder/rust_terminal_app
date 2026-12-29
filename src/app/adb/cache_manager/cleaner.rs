use std::process::Command;

use console::style;
use dialoguer::{Confirm, MultiSelect, theme::ColorfulTheme};

use crate::app::adb::AdbContext;

#[derive(Debug, Clone, Copy)]
enum AppType {
    All,
    User,
    System,
}

#[derive(Debug, Clone)]
struct CacheInfo {
    package: String,
    path: String,
    size: u64,
}

// ─────────────────────────────────────
// ADB Command
// ─────────────────────────────────────

fn adb_shell(context: &AdbContext, args: &[&str]) -> Option<String> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(&context.serial)
        .arg("shell")
        .args(args)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

// ─────────────────────────────────────
// Package Scanner
// ─────────────────────────────────────

fn get_packages(context: &AdbContext, app_type: AppType) -> Vec<String> {
    let filter = match app_type {
        AppType::All => None,
        AppType::User => Some("-3"),
        AppType::System => Some("-s"),
    };

    let output = match filter {
        Some(filter) => adb_shell(context, &["pm", "list", "packages", filter]),
        None => adb_shell(context, &["pm", "list", "packages"]),
    };

    let Some(output) = output else {
        return Vec::new();
    };

    output
        .lines()
        .filter_map(|line| line.trim().strip_prefix("package:"))
        .map(str::trim)
        .filter(|package| !package.is_empty())
        .map(String::from)
        .collect()
}

// ─────────────────────────────────────
// Cache Scanner
// ─────────────────────────────────────

fn scan_cache(context: &AdbContext, app_type: AppType) -> Vec<CacheInfo> {
    let packages = get_packages(context, app_type);
    let mut caches = Vec::new();

    for package in packages {
        let path = format!("/sdcard/Android/data/{}/cache", package);

        let output = adb_shell(context, &["du", "-sk", &path]);

        let Some(output) = output else {
            continue;
        };

        let Some(size_kb) = output
            .split_whitespace()
            .next()
            .and_then(|value| value.parse::<u64>().ok())
        else {
            continue;
        };

        if size_kb == 0 {
            continue;
        }

        caches.push(CacheInfo {
            package,
            path,
            size: size_kb.saturating_mul(1024),
        });
    }

    caches
}

// ─────────────────────────────────────
// Cache Cleaner
// ─────────────────────────────────────

fn clean_cache(context: &AdbContext, cache: &CacheInfo) -> bool {
    // Only remove contents inside the cache directory.
    // Do not remove the cache directory itself.
    let output = Command::new("adb")
        .arg("-s")
        .arg(&context.serial)
        .arg("shell")
        .arg("find")
        .arg(&cache.path)
        .args([
            "-mindepth",
            "1",
            "-maxdepth",
            "1",
            "-exec",
            "rm",
            "-rf",
            "{}",
            "+",
        ])
        .output();

    match output {
        Ok(output) if output.status.success() => true,
        _ => false,
    }
}

// ─────────────────────────────────────
// Format Size
// ─────────────────────────────────────

fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let size = bytes as f64;

    if size >= GB {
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
// Clean Selected Cache
// ─────────────────────────────────────

pub fn clean_selected_cache(context: &AdbContext) {
    println!("\n{}", style("Scanning available cache...").cyan());

    let caches = scan_cache(context, AppType::All);

    if caches.is_empty() {
        println!("{}", style("No accessible cache found.").yellow());
        return;
    }

    let items: Vec<String> = caches
        .iter()
        .map(|cache| format!("{:<40} {:>12}", cache.package, format_size(cache.size)))
        .collect();

    let selected = MultiSelect::with_theme(&ColorfulTheme::default())
        .with_prompt("Select cache to clean")
        .items(&items)
        .interact_opt();

    let selected = match selected {
        Ok(Some(selected)) if !selected.is_empty() => selected,
        Ok(Some(_)) | Ok(None) => return,
        Err(error) => {
            eprintln!("Selection error: {error}");
            return;
        }
    };

    let total_size: u64 = selected.iter().map(|&index| caches[index].size).sum();

    println!();
    println!("Selected Apps : {}", selected.len());
    println!("Total Cache   : {}", format_size(total_size));

    let confirmed = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Clean selected cache?")
        .default(false)
        .interact()
        .unwrap_or(false);

    if !confirmed {
        return;
    }

    let mut success = 0usize;
    let mut failed = 0usize;

    for index in selected {
        let cache = &caches[index];

        print!("Cleaning {} ... ", cache.package);

        if clean_cache(context, cache) {
            println!("{}", style("OK").green());
            success += 1;
        } else {
            println!("{}", style("FAILED").red());
            failed += 1;
        }
    }

    println!();
    println!("Successful : {}", style(success).green());
    println!("Failed     : {}", style(failed).red());
}

// ─────────────────────────────────────
// Clean Cache By App Type
// ─────────────────────────────────────

fn clean_cache_by_type(context: &AdbContext, app_type: AppType, title: &str) {
    println!("\n{}", style(title).cyan().bold());

    let caches = scan_cache(context, app_type);

    clean_cache_list(context, &caches);
}

// ─────────────────────────────────────
// Clean Cache List
// ─────────────────────────────────────

fn clean_cache_list(context: &AdbContext, caches: &[CacheInfo]) {
    if caches.is_empty() {
        println!("{}", style("No accessible cache found.").yellow());
        return;
    }

    let total_size: u64 = caches.iter().map(|cache| cache.size).sum();

    println!("Apps       : {}", caches.len());
    println!("Total Size : {}", format_size(total_size));

    let confirmed = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Continue cleaning?")
        .default(false)
        .interact()
        .unwrap_or(false);

    if !confirmed {
        return;
    }

    let mut success = 0usize;
    let mut failed = 0usize;

    for cache in caches {
        print!("Cleaning {} ... ", cache.package);

        if clean_cache(context, cache) {
            println!("{}", style("OK").green());
            success += 1;
        } else {
            println!("{}", style("FAILED").red());
            failed += 1;
        }
    }

    println!();
    println!("Successful : {}", style(success).green());
    println!("Failed     : {}", style(failed).red());
}

// ─────────────────────────────────────
// Public Functions
// ─────────────────────────────────────

pub fn clean_all_available_cache(context: &AdbContext) {
    clean_cache_by_type(context, AppType::All, "Cleaning All Available App Cache");
}

pub fn clean_user_app_cache(context: &AdbContext) {
    clean_cache_by_type(context, AppType::User, "Cleaning User App Cache");
}

pub fn clean_system_app_cache(context: &AdbContext) {
    clean_cache_by_type(context, AppType::System, "Cleaning System App Cache");
}

pub fn clean_external_cache(context: &AdbContext) {
    clean_cache_by_type(context, AppType::All, "Cleaning External App Cache");
}
