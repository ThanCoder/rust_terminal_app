use std::process::Command;

use console::style;
use dialoguer::{Input, theme::ColorfulTheme};

use crate::app::adb::AdbContext;

#[derive(Debug, Clone)]
struct CacheInfo {
    package: String,
    path: String,
    size: u64,
}

pub fn show_cache_details(context: &AdbContext) {
    println!("\n{}", style("Scanning App Cache...").cyan());

    let caches = scan_app_cache(context);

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

    let total: u64 = caches.iter().map(|c| c.size).sum();

    println!(
        "{:<45} {:>12}",
        "Total:",
        style(format_size(total)).green().bold()
    );
}

pub fn show_largest_cache(context: &AdbContext) {
    println!("\n{}", style("Finding Largest Cache...").cyan());

    let mut caches = scan_app_cache(context);

    if caches.is_empty() {
        println!("{}", style("No accessible cache found.").yellow());
        return;
    }

    caches.sort_by(|a, b| b.size.cmp(&a.size));

    println!();

    println!("{:<5} {:<40} {:>12}", "Rank", "Package", "Cache Size");

    println!("{}", "-".repeat(60));

    for (index, cache) in caches.iter().take(10).enumerate() {
        println!(
            "{:<5} {:<40} {:>12}",
            index + 1,
            cache.package,
            style(format_size(cache.size)).yellow()
        );
    }
}

pub fn show_cache_summary(context: &AdbContext) {
    println!("\n{}", style("Cache Summary").cyan().bold());

    let caches = scan_app_cache(context);

    if caches.is_empty() {
        println!("{}", style("No accessible cache found.").yellow());
        return;
    }

    let total_size: u64 = caches.iter().map(|c| c.size).sum();

    let app_count = caches.len();

    let average = total_size / app_count as u64;

    let largest = caches.iter().max_by_key(|c| c.size).unwrap();

    println!();

    println!("Device       : {}", context.serial);

    println!("Scanned Apps : {}", app_count);

    println!(
        "Total Cache  : {}",
        style(format_size(total_size)).green().bold()
    );

    println!("Average      : {}", format_size(average));

    println!("Largest App  : {}", largest.package);

    println!("Largest Size : {}", format_size(largest.size));
}

pub fn search_app_cache(context: &AdbContext) {
    let query: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt("Enter package name")
        .interact_text()
        .unwrap_or_default();

    if query.trim().is_empty() {
        return;
    }

    println!("\n{}", style("Searching...").cyan());

    let caches = scan_app_cache(context);

    let results: Vec<_> = caches
        .iter()
        .filter(|cache| cache.package.to_lowercase().contains(&query.to_lowercase()))
        .collect();

    if results.is_empty() {
        println!("{}", style("No matching cache found.").yellow());
        return;
    }

    println!();

    for cache in results {
        println!("{}", style(&cache.package).green().bold());

        println!("Path : {}", cache.path);

        println!("Size : {}", format_size(cache.size));

        println!();
    }
}
pub fn analyze_storage_usage(context: &AdbContext) {
    println!("\n{}", style("Analyzing Device Storage...").cyan().bold());

    let output = adb_shell(context, &["df", "-h", "/data", "/sdcard"]);

    let Some(output) = output else {
        println!("{}", style("Failed to retrieve storage information.").red());
        return;
    };

    println!();

    println!("{}", style(&output).white());

    println!();

    // Cache Summary
    let caches = scan_app_cache(context);

    let total_cache: u64 = caches.iter().map(|cache| cache.size).sum();

    println!("{}", style("Cache Analysis").cyan().bold());

    println!("Scanned Apps : {}", caches.len());

    println!(
        "Total Cache  : {}",
        style(format_size(total_cache)).yellow().bold()
    );

    if total_cache >= 1024 * 1024 * 1024 {
        println!("{}", style("Large cache usage detected!").yellow().bold());
    } else {
        println!("{}", style("Cache usage looks reasonable.").green());
    }
}

// ADB Command Executor
fn adb_shell(context: &AdbContext, command: &[&str]) -> Option<String> {
    let output = Command::new("adb")
        .arg("-s")
        .arg(&context.serial)
        .arg("shell")
        .args(command)
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

// Get Installed Packages
fn get_packages(context: &AdbContext) -> Vec<String> {
    let output = match adb_shell(context, &["pm", "list", "packages", "-3"]) {
        Some(output) => output,
        None => return Vec::new(),
    };

    output
        .lines()
        .filter_map(|line| line.strip_prefix("package:"))
        .map(str::trim)
        .map(String::from)
        .collect()
}

// Scan External Cache
fn scan_app_cache(context: &AdbContext) -> Vec<CacheInfo> {
    let packages = get_packages(context);
    let mut caches = Vec::new();

    for package in packages {
        let path = format!("/sdcard/Android/data/{}/cache", package);

        let output = Command::new("adb")
            .args(["-s", &context.serial, "shell", "du", "-sk", &path])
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

        let size = size_kb * 1024;

        if size == 0 {
            continue;
        }

        caches.push(CacheInfo {
            package,
            path,
            size,
        });
    }

    caches
}

// Format Bytes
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
