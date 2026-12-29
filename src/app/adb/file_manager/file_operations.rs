use std::process::Command;

use console::style;
use dialoguer::{Confirm, Input, theme::ColorfulTheme};

use crate::app::adb::AdbContext;

// --------------------------------------------------
// Search Files
// --------------------------------------------------

pub fn search_files(context: &AdbContext) {
    println!("\n{}", style("SEARCH FILES").cyan().bold());

    let directory = input("Search Directory", "/sdcard");
    let keyword = input("File Name", "");

    if keyword.is_empty() {
        println!("{}", style("Search keyword cannot be empty!").red());
        return;
    }

    let path = normalize_path(&directory);

    let command = format!(
        "find {} -iname {} -print 2>/dev/null",
        shell_quote(&path),
        shell_quote(&format!("*{keyword}*")),
    );

    match adb_shell(context, &command) {
        Ok(output) => {
            let results: Vec<&str> = output
                .lines()
                .filter(|line| !line.trim().is_empty())
                .collect();

            println!("\nFound: {}", style(results.len()).green().bold());

            if results.is_empty() {
                println!("{}", style("No files found.").yellow());
            } else {
                for (index, file) in results.iter().enumerate() {
                    println!("{}. {}", style(index + 1).cyan(), file);
                }
            }
        }
        Err(error) => show_error(&error),
    }

    pause();
}

// --------------------------------------------------
// Create File
// --------------------------------------------------

pub fn create_file(context: &AdbContext) {
    println!("\n{}", style("CREATE FILE").cyan().bold());

    let path = input("File Path", "/sdcard/new_file.txt");
    let path = normalize_path(&path);

    if !validate_target(&path) {
        return;
    }

    let command = format!("touch -- {}", shell_quote(&path));

    execute_operation(context, &command, "File created successfully!");
}

// --------------------------------------------------
// Create Directory
// --------------------------------------------------

pub fn create_directory(context: &AdbContext) {
    println!("\n{}", style("CREATE DIRECTORY").cyan().bold());

    let path = input("Directory Path", "/sdcard/New Folder");
    let path = normalize_path(&path);

    if !validate_target(&path) {
        return;
    }

    let command = format!("mkdir -- {}", shell_quote(&path));

    execute_operation(context, &command, "Directory created successfully!");
}

// --------------------------------------------------
// Rename File
// --------------------------------------------------

pub fn rename_file(context: &AdbContext) {
    println!("\n{}", style("RENAME FILE").cyan().bold());

    let source = input("Current File Path", "/sdcard/old.txt");
    let destination = input("New File Path", "/sdcard/new.txt");

    let source = normalize_path(&source);
    let destination = normalize_path(&destination);

    if !validate_target(&source) || !validate_target(&destination) {
        return;
    }

    let command = format!(
        "mv -- {} {}",
        shell_quote(&source),
        shell_quote(&destination),
    );

    execute_operation(context, &command, "Renamed successfully!");
}

// --------------------------------------------------
// Copy File / Directory
// --------------------------------------------------

pub fn copy_file(context: &AdbContext) {
    println!("\n{}", style("COPY FILE").cyan().bold());

    let source = input("Source Path", "/sdcard/source.txt");
    let destination = input("Destination Path", "/sdcard/copy.txt");

    let source = normalize_path(&source);
    let destination = normalize_path(&destination);

    if !validate_target(&source) || !validate_target(&destination) {
        return;
    }

    let command = format!(
        "cp -r -- {} {}",
        shell_quote(&source),
        shell_quote(&destination),
    );

    execute_operation(context, &command, "Copied successfully!");
}

// --------------------------------------------------
// Move File / Directory
// --------------------------------------------------

pub fn move_file(context: &AdbContext) {
    println!("\n{}", style("MOVE FILE").cyan().bold());

    let source = input("Source Path", "/sdcard/source.txt");
    let destination = input("Destination Path", "/sdcard/Folder/source.txt");

    let source = normalize_path(&source);
    let destination = normalize_path(&destination);

    if !validate_target(&source) || !validate_target(&destination) {
        return;
    }

    let command = format!(
        "mv -- {} {}",
        shell_quote(&source),
        shell_quote(&destination),
    );

    execute_operation(context, &command, "Moved successfully!");
}

// --------------------------------------------------
// Delete File / Directory
// --------------------------------------------------

pub fn delete_file(context: &AdbContext) {
    println!("\n{}", style("DELETE FILE").red().bold());

    let path = input("File / Directory Path", "/sdcard/old_file.txt");
    let path = normalize_path(&path);

    if !validate_target(&path) {
        return;
    }

    println!("\nTarget: {}", style(&path).yellow().bold());

    let confirmed = Confirm::with_theme(&ColorfulTheme::default())
        .with_prompt("Are you sure you want to delete this?")
        .default(false)
        .interact()
        .unwrap_or(false);

    if !confirmed {
        println!("{}", style("Cancelled.").yellow());
        return;
    }

    let command = format!("rm -rf -- {}", shell_quote(&path));

    execute_operation(context, &command, "Deleted successfully!");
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
// Operation Helper
// --------------------------------------------------

fn execute_operation(context: &AdbContext, command: &str, success_message: &str) {
    match adb_shell(context, command) {
        Ok(_) => {
            println!("{}", style(success_message).green().bold());
        }
        Err(error) => {
            show_error(&error);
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

fn normalize_path(path: &str) -> String {
    let path = path.trim();

    if path.is_empty() {
        return String::new();
    }

    let path = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("/{path}")
    };

    if path.len() > 1 {
        path.trim_end_matches('/').to_string()
    } else {
        path
    }
}

fn validate_target(path: &str) -> bool {
    if path.is_empty() || !path.starts_with('/') {
        show_error("Invalid path.");
        return false;
    }

    // Protect important Android directories.
    let protected = [
        "/",
        "/data",
        "/system",
        "/vendor",
        "/product",
        "/storage",
        "/sdcard",
        "/metadata",
    ];

    if protected.contains(&path) {
        show_error("This directory is protected.");
        return false;
    }

    true
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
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
