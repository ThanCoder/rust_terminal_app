use std::process::Command;

use console::style;

use crate::app::adb::AdbContext;

#[derive(Debug, Clone, Copy)]
enum AppType {
    All,
    User,
    System,
}

#[derive(Debug, Clone)]
pub struct CacheInfo {
    pub package: String,
    #[allow(dead_code)]
    pub path: String,
    pub size: u64,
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
        .filter_map(|line| line.strip_prefix("package:"))
        .map(str::trim)
        .filter(|package| !package.is_empty())
        .map(String::from)
        .collect()
}

// ─────────────────────────────────────
// Cache Scanner
// ─────────────────────────────────────

fn scan_packages(context: &AdbContext, app_type: AppType, external_only: bool) -> Vec<CacheInfo> {
    let packages = get_packages(context, app_type);
    let mut caches = Vec::new();

    for package in packages {
        let path = if external_only {
            format!("/sdcard/Android/data/{package}/cache")
        } else {
            format!("/sdcard/Android/data/{package}/cache")
        };

        let output = Command::new("adb")
            .arg("-s")
            .arg(&context.serial)
            .arg("shell")
            .arg("du")
            .arg("-sk")
            .arg(&path)
            .output();

        let Ok(output) = output else {
            continue;
        };

        if !output.status.success() {
            continue;
        }

        let result = String::from_utf8_lossy(&output.stdout);

        let Some(size_kb) = result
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
// Public Functions
// ─────────────────────────────────────

pub fn scan_all_app_cache(context: &AdbContext) {
    println!("{}", style("Scanning all app cache...").cyan());

    let caches = scan_packages(context, AppType::All, false);

    show_scan_result(&caches);
}

pub fn scan_user_app_cache(context: &AdbContext) {
    println!("{}", style("Scanning user app cache...").cyan());

    let caches = scan_packages(context, AppType::User, false);

    show_scan_result(&caches);
}

pub fn scan_system_app_cache(context: &AdbContext) {
    println!("{}", style("Scanning system app cache...").cyan());

    let caches = scan_packages(context, AppType::System, false);

    show_scan_result(&caches);
}

pub fn scan_external_cache(context: &AdbContext) {
    println!("{}", style("Scanning external cache...").cyan());

    let caches = scan_packages(context, AppType::All, true);

    show_scan_result(&caches);
}

// ─────────────────────────────────────
// Display
// ─────────────────────────────────────

fn show_scan_result(caches: &[CacheInfo]) {
    if caches.is_empty() {
        println!("{}", style("No accessible cache found.").yellow());
        return;
    }

    println!();

    println!("{:<5} {:<40} {:>12}", "No.", "Package", "Cache Size");

    println!("{}", "-".repeat(60));

    for (index, cache) in caches.iter().enumerate() {
        println!(
            "{:<5} {:<40} {:>12}",
            index + 1,
            cache.package,
            format_size(cache.size)
        );
    }

    println!("{}", "-".repeat(60));

    let total: u64 = caches.iter().map(|cache| cache.size).sum();

    println!("Total Cache: {}", style(format_size(total)).green().bold());
}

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
