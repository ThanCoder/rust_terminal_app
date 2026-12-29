use console::style;
use dialoguer::{Confirm, Input, Select, theme::ColorfulTheme};
use std::{
    path::{Path, PathBuf},
    process::Command,
};

use crate::app::adb::{
    AdbContext,
    file_manager::{
        browse::{FileEntry, format_size},
        transfer::{pull_file, push_file},
    },
};

pub fn show_info_option(context: &AdbContext, entry: &FileEntry) {
    loop {
        println!();

        println!(
            "{}",
            style("╔══════════════════════════════════════════╗").cyan()
        );
        println!(
            "{}",
            style("║               FILE DETAILS               ║")
                .cyan()
                .bold()
        );
        println!(
            "{}",
            style("╚══════════════════════════════════════════╝").cyan()
        );

        println!(
            "{} {}",
            style("Name        :").dim(),
            style(&entry.name).green().bold()
        );

        println!(
            "{} {}",
            style("Path        :").dim(),
            style(&entry.path).yellow()
        );

        println!(
            "{} {}",
            style("Type        :").dim(),
            if entry.is_dir {
                style("Directory").blue()
            } else {
                style("File").green()
            }
        );

        println!(
            "{} {}",
            style("Size        :").dim(),
            format_size(&entry.size)
        );

        println!("{} {}", style("Permissions :").dim(), entry.permissions);

        println!(
            "{}",
            style("────────────────────────────────────────────").dim()
        );

        let mut items = Vec::new();

        if entry.is_dir {
            items.push("Pull Directory (Android -> PC)");
            items.push("Push Directory (PC -> Android)");
            items.push("Delete Directory");
        } else {
            items.push("Pull File (Android -> PC)");
            items.push("Push File (PC -> Android)");
            items.push("Delete File");
        }

        items.push("Rename");
        items.push("Copy");
        items.push("Move");
        items.push("Refresh Information");
        items.push("Back");

        let selected = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("File Actions")
            .items(&items)
            .default(0)
            .interact_opt();

        match selected {
            Ok(Some(0)) => {
                pull_file(context, &entry.path);
            }

            Ok(Some(1)) => {
                let parent = PathBuf::from(entry.path.to_string())
                    .parent()
                    .unwrap_or(Path::new("/sdcard"))
                    .to_string_lossy()
                    .to_string();
                push_file(context, &parent);
            }

            Ok(Some(2)) => {
                delete_file(context, &entry.path);
                break;
            }

            Ok(Some(3)) => {
                rename_file(context, &entry.path);
                break;
            }

            Ok(Some(4)) => {
                copy_file(context, &entry.path);
            }

            Ok(Some(5)) => {
                move_file(context, &entry.path);
                break;
            }

            Ok(Some(6)) => {
                break;
            }

            Ok(Some(7)) | Ok(None) => break,

            Err(error) => {
                eprintln!("Menu error: {error}");
                break;
            }

            _ => {}
        }
    }
}

// --------------------------------------------------
// Delete File / Directory
// --------------------------------------------------

pub fn delete_file(context: &AdbContext, path: &str) {
    println!("\n{}", style("DELETE FILE").red().bold());

    println!("Target: {}", style(path).yellow());

    if !valid_remote_path(path) {
        return;
    }

    if !confirm_action("Are you sure you want to delete this?") {
        return;
    }

    let command = format!("rm -rf -- {}", shell_quote(path));

    execute_shell(context, &command, "Deleted successfully!");
}

// --------------------------------------------------
// Rename File / Directory
// --------------------------------------------------

pub fn rename_file(context: &AdbContext, path: &str) {
    println!("\n{}", style("RENAME FILE").cyan().bold());

    println!("Current: {}", style(path).yellow());

    if !valid_remote_path(path) {
        return;
    }

    let new_name = input("New Name", "");

    if new_name.is_empty() || new_name.contains('/') {
        show_error("Please enter a valid file name.");
        pause();
        return;
    }

    let destination = join_path(parent_directory(path).as_str(), &new_name);

    let command = format!("mv -- {} {}", shell_quote(path), shell_quote(&destination));

    if confirm_action(&format!("Rename to {new_name}?")) {
        execute_shell(context, &command, "Renamed successfully!");
    }
}

// --------------------------------------------------
// Copy File / Directory
// --------------------------------------------------

pub fn copy_file(context: &AdbContext, path: &str) {
    println!("\n{}", style("COPY FILE").cyan().bold());

    println!("Source: {}", style(path).yellow());

    if !valid_remote_path(path) {
        return;
    }

    let destination = input("Destination Path", "/sdcard/");

    if !valid_remote_path(&destination) {
        return;
    }

    if !confirm_action("Copy this file / directory?") {
        return;
    }

    let command = format!(
        "cp -r -- {} {}",
        shell_quote(path),
        shell_quote(&destination)
    );

    execute_shell(context, &command, "Copied successfully!");
}

// --------------------------------------------------
// Move File / Directory
// --------------------------------------------------

pub fn move_file(context: &AdbContext, path: &str) {
    println!("\n{}", style("MOVE FILE").cyan().bold());

    println!("Source: {}", style(path).yellow());

    if !valid_remote_path(path) {
        return;
    }

    let destination = input("Destination Path", "/sdcard/");

    if !valid_remote_path(&destination) {
        return;
    }

    if !confirm_action("Move this file / directory?") {
        return;
    }

    let command = format!("mv -- {} {}", shell_quote(path), shell_quote(&destination));

    execute_shell(context, &command, "Moved successfully!");
}

// --------------------------------------------------
// ADB Shell
// --------------------------------------------------

fn execute_shell(context: &AdbContext, command: &str, success_message: &str) {
    let output = Command::new("adb")
        .args(["-s", &context.serial, "shell", command])
        .output();

    handle_result(output, success_message);
}

fn handle_result(result: std::io::Result<std::process::Output>, success_message: &str) {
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
            show_error(&format!("ADB error: {error}"));
        }
    }

    pause();
}

// --------------------------------------------------
// Helpers
// --------------------------------------------------

fn input(prompt: &str, default: &str) -> String {
    Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .default(default.to_string())
        .interact_text()
        .unwrap_or_default()
}

fn confirm_action(message: &str) -> bool {
    Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt(message)
        .default(false)
        .interact()
        .unwrap_or(false)
}

fn valid_remote_path(path: &str) -> bool {
    let path = path.trim();

    if !path.starts_with('/') || path.contains('\0') {
        show_error("Invalid Android path.");
        return false;
    }

    let normalized = path.trim_end_matches('/');

    let protected = [
        "",
        "/",
        "/data",
        "/system",
        "/vendor",
        "/product",
        "/storage",
        "/sdcard",
        "/metadata",
    ];

    if protected.contains(&normalized) {
        show_error("This path is protected.");
        return false;
    }

    true
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn parent_directory(path: &str) -> String {
    let path = path.trim_end_matches('/');

    match path.rfind('/') {
        Some(0) => "/".to_string(),
        Some(index) => path[..index].to_string(),
        _ => "/".to_string(),
    }
}

fn join_path(parent: &str, name: &str) -> String {
    if parent == "/" {
        format!("/{name}")
    } else {
        format!("{}/{name}", parent.trim_end_matches('/'))
    }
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
