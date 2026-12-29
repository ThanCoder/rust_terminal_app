use std::{fs, path::Path, process::Command};

use console::style;
use dialoguer::{Confirm, Input, theme::ColorfulTheme};
use home::home_dir;

use crate::app::adb::AdbContext;

// --------------------------------------------------
// Push File: PC -> Android
// --------------------------------------------------

pub fn push_file(context: &AdbContext, android_path: &str) {
    println!("\n{}", style("PUSH FILE (PC -> ANDROID)").cyan().bold());

    let parent = Path::new(android_path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("/storage/emulated/0"));

    let parent = parent.to_string_lossy().into_owned();

    let local_path = input("Local File / Directory Path", "");

    if local_path.is_empty() {
        return;
    }

    let local_path = local_path
        .trim()
        .trim_matches('\'')
        .trim_matches('"')
        .to_string();

    if !Path::new(&local_path).exists() {
        show_error("Local path does not exist.");
        pause();
        return;
    }

    if !confirm_transfer("Push", &local_path, &parent) {
        return;
    }

    let output = Command::new("adb")
        .args(["-s", &context.serial, "push", &local_path, &parent])
        .output();

    handle_transfer(output, "Push completed successfully!");
}

// --------------------------------------------------
// Pull File: Android -> PC
// --------------------------------------------------

pub fn pull_file(context: &AdbContext, android_path: &str) {
    println!("\n{}", style("PULL FILE (ANDROID -> PC)").cyan().bold());

    let remote_path = input("Android File / Directory Path", android_path);

    if remote_path.is_empty() || !remote_path.starts_with('/') {
        show_error("Invalid Android source path.");
        pause();
        return;
    }
    let download_path: String = if let Some(home) = home_dir() {
        let dir = home.join("Downloads");

        if !dir.exists() {
            fs::create_dir_all(&dir).expect("Failed to create Downloads directory");
        }

        dir.to_string_lossy().into_owned()
    } else {
        "/storage/emulated/0".to_string()
    };

    let local_path = input("Local Destination Path", &download_path);

    if local_path.is_empty() {
        return;
    }

    let local = Path::new(&local_path);

    if local.exists() && !confirm_overwrite(&local_path) {
        return;
    }

    if let Some(parent) = local.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            if let Err(error) = fs::create_dir_all(parent) {
                show_error(&format!("Cannot create destination directory: {error}"));
                pause();
                return;
            }
        }
    }

    if !confirm_transfer("Pull", &remote_path, &local_path) {
        return;
    }

    let output = Command::new("adb")
        .args(["-s", &context.serial, "pull", &remote_path, &local_path])
        .output();

    handle_transfer(output, "Pull completed successfully!");
}

// --------------------------------------------------
// Transfer Helpers
// --------------------------------------------------

fn confirm_transfer(action: &str, source: &str, destination: &str) -> bool {
    println!();

    println!("Action      : {}", style(action).cyan().bold());
    println!("Source      : {source}");
    println!("Destination : {destination}");

    Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Start transfer?")
        .default(true)
        .interact()
        .unwrap_or(false)
}

fn confirm_overwrite(path: &str) -> bool {
    println!(
        "{}",
        style(format!("Destination already exists: {path}")).yellow()
    );

    Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Continue and overwrite existing destination?")
        .default(false)
        .interact()
        .unwrap_or(false)
}

fn handle_transfer(result: std::io::Result<std::process::Output>, success_message: &str) {
    match result {
        Ok(output) if output.status.success() => {
            println!();
            println!("{}", style(success_message).green().bold());

            let stdout = String::from_utf8_lossy(&output.stdout);

            if !stdout.trim().is_empty() {
                println!("{stdout}");
            }
        }

        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);

            show_error(if !stderr.trim().is_empty() {
                stderr.trim()
            } else {
                stdout.trim()
            });
        }

        Err(error) => {
            show_error(&format!("Failed to execute ADB: {error}"));
        }
    }

    pause();
}

// --------------------------------------------------
// Input Helpers
// --------------------------------------------------

fn input(prompt: &str, default: &str) -> String {
    Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .default(default.to_string())
        .interact_text()
        .unwrap_or_default()
}

fn show_error(message: &str) {
    eprintln!("{} {}", style("Error:").red().bold(), message);
}

fn pause() {
    let _ = Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("Press Enter to continue")
        .allow_empty(true)
        .interact_text();
}
