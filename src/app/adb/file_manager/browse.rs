use std::process::Command;

use console::style;
use dialoguer::{Input, Select, theme::ColorfulTheme};

use crate::app::adb::{
    AdbContext,
    file_manager::{file_info_option::show_info_option, transfer::push_file},
};

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub is_dir: bool,
    pub size: String,
    pub permissions: String,
    pub path: String,
}

pub fn browse_files(context: &AdbContext) {
    browse_directory(context, "/storage/emulated/0");
}

pub fn browse_directory(context: &AdbContext, path: &str) {
    let mut current_path = path.to_string();

    loop {
        println!();

        println!(
            "{}",
            style("╔══════════════════════════════════════╗").cyan()
        );
        println!(
            "{}",
            style("║            FILE BROWSER             ║")
                .cyan()
                .bold()
        );
        println!(
            "{}",
            style("╚══════════════════════════════════════╝").cyan()
        );

        println!("Device : {}", style(&context.serial).green());
        println!("Path   : {}", style(&current_path).yellow().bold());
        println!();

        let entries = match get_directory_entries(context, &current_path) {
            Ok(entries) => entries,
            Err(error) => {
                eprintln!("{}", style(format!("Error: {error}")).red());
                pause();

                if current_path != "/" {
                    current_path = parent_directory(&current_path);
                } else {
                    break;
                }

                continue;
            }
        };

        let mut items: Vec<String> = entries
            .iter()
            .map(|entry| {
                if entry.is_dir {
                    format!(
                        "{:<35} {:>10}  {}",
                        format!("📁 {}", entry.name),
                        entry.size,
                        entry.permissions
                    )
                } else {
                    format!(
                        "{:<35} {:>10}  {}",
                        format!("📄 {}", entry.name),
                        entry.size,
                        entry.permissions
                    )
                }
            })
            .collect();

        items.push("────────────────────────────────────────".to_string());
        items.push("⬆  Parent Directory".to_string());
        items.push("⬆  Push File (PC -> Android)".to_string());
        items.push("🔄 Refresh".to_string());
        items.push("📂 Go To Path".to_string());
        items.push("↩  Back".to_string());

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select File / Directory")
            .items(&items)
            .default(0)
            .interact_opt();

        let index = match selection {
            Ok(Some(index)) => index,
            Ok(None) => break,
            Err(error) => {
                eprintln!("Selection error: {error}");
                break;
            }
        };

        if index < entries.len() {
            let entry = &entries[index];

            if entry.is_dir {
                current_path = join_path(&current_path, &entry.name);
            } else {
                show_file_info(context, entry, &current_path);
            }
        } else {
            match index - entries.len() {
                0 => {
                    // Separator
                }
                1 => {
                    // Parent Directory
                    if current_path != "/" {
                        current_path = parent_directory(&current_path);
                    }
                }
                2 => {
                    // Push File
                    push_file(context, &current_path);
                }
                3 => {
                    // Refresh
                }
                4 => {
                    // Go To Path
                    let new_path: String = match Input::with_theme(&ColorfulTheme::default())
                        .with_prompt("Enter Android path")
                        .default(current_path.clone())
                        .interact_text()
                    {
                        Ok(path) => path,
                        Err(_) => continue,
                    };

                    current_path = normalize_path(&new_path);
                }
                5 => {
                    // Back
                    break;
                }
                _ => {}
            }
        }
    }
}

pub fn browse_sd_card(context: &AdbContext) {
    let volumes = match get_sd_card_volumes(context) {
        Ok(volumes) => volumes,
        Err(error) => {
            eprintln!("{}", style(format!("Error: {error}")).red());
            pause();
            return;
        }
    };

    if volumes.is_empty() {
        println!("{}", style("No mounted SD Card found!").yellow());
        pause();
        return;
    }

    let items: Vec<String> = volumes.iter().map(|volume| volume.clone()).collect();

    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select SD Card")
        .items(&items)
        .default(0)
        .interact_opt();

    match selection {
        Ok(Some(index)) => browse_directory(context, &volumes[index]),
        Ok(None) => {}
        Err(error) => eprintln!("Selection error: {error}"),
    }
}

// --------------------------------------------------
// ADB
// --------------------------------------------------

fn adb_shell(context: &AdbContext, command: &str) -> Result<String, String> {
    let output = Command::new("adb")
        .args(["-s", &context.serial, "shell", command])
        .output()
        .map_err(|e| format!("Failed to execute ADB: {e}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn get_directory_entries(context: &AdbContext, path: &str) -> Result<Vec<FileEntry>, String> {
    let quoted_path = shell_quote(path);

    // Check directory first.
    let check_command = format!("test -d {quoted_path} && echo OK || echo ERROR");

    let check = adb_shell(context, &check_command)?;

    if !check.trim().lines().any(|line| line == "OK") {
        return Err(format!("Directory not found or inaccessible: {path}"));
    }

    // -1 : One entry per line
    // -A : Show hidden files except . and ..
    // -p : Append / to directory names
    let command = format!("ls -1Ap {quoted_path}");

    let output = adb_shell(context, &command)?;

    let mut entries = Vec::new();

    for line in output.lines() {
        let name = line.trim_end_matches('\r');

        if name.is_empty() {
            continue;
        }

        let is_dir = name.ends_with('/');

        let clean_name = if is_dir {
            name.trim_end_matches('/')
        } else {
            name
        };

        if clean_name.is_empty() {
            continue;
        }

        let full_path = join_path(path, clean_name);
        let size = if is_dir {
            "".to_string()
        } else {
            get_entry_size(context, &full_path)
        };

        entries.push(FileEntry {
            name: clean_name.to_string(),
            is_dir,
            size: format_size(&size),
            permissions: "-".to_string(),
            path: full_path,
        });
    }

    // Directories first, then alphabetical order.
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    Ok(entries)
}

fn get_sd_card_volumes(context: &AdbContext) -> Result<Vec<String>, String> {
    let output = adb_shell(context, "sm list-volumes public")?;

    let mut volumes = Vec::new();

    for line in output.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        // Example:
        // public:179,65 mounted 1234-5678
        if parts.len() >= 3 && parts[1] == "mounted" {
            let uuid = parts[2];

            if uuid.contains('-') {
                volumes.push(format!("/storage/{uuid}"));
            }
        }
    }

    Ok(volumes)
}

// --------------------------------------------------
// File Information
// --------------------------------------------------

fn show_file_info(context: &AdbContext, entry: &FileEntry, parent_path: &str) {
    let full_path = join_path(parent_path, &entry.name);

    println!();

    println!(
        "{}",
        style("╔══════════════════════════════════════╗").cyan()
    );
    println!(
        "{}",
        style("║             FILE INFO               ║")
            .cyan()
            .bold()
    );
    println!(
        "{}",
        style("╚══════════════════════════════════════╝").cyan()
    );

    println!("Name        : {}", style(&entry.name).green());
    println!("Path        : {}", full_path);
    println!(
        "Type        : {}",
        if entry.is_dir { "Directory" } else { "File" }
    );
    println!("Size        : {} bytes", entry.size);
    println!("Permissions : {}", entry.permissions);

    show_info_option(context, entry);
}

// fn show_info_option(context: &AdbContext, entry: &FileEntry) {
//     let items = vec![
//         "Pull File (Android -> PC)",
//         "Push File (PC -> Android)",
//         "Press Enter to continue",
//     ];
//     let selected = Select::new()
//         .items(&items)
//         .with_prompt("Choose Option")
//         .interact()
//         .unwrap();

//     match selected {
//         0 => {
//             pull_file(context, &entry.path);
//         }
//         1 => {}
//         _ => {}
//     }
// }

// --------------------------------------------------
// Path Helpers
// --------------------------------------------------

fn join_path(parent: &str, name: &str) -> String {
    if parent == "/" {
        format!("/{name}")
    } else {
        format!("{}/{name}", parent.trim_end_matches('/'))
    }
}

fn parent_directory(path: &str) -> String {
    let path = path.trim_end_matches('/');

    match path.rfind('/') {
        Some(0) => "/".to_string(),
        Some(index) => path[..index].to_string(),
        None => "/".to_string(),
    }
}

fn normalize_path(path: &str) -> String {
    let path = path.trim();

    if path.is_empty() {
        return "/".to_string();
    }

    if path.starts_with('/') {
        path.trim_end_matches('/').to_string()
    } else {
        format!("/{}", path.trim_end_matches('/'))
    }
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
fn pause() {
    let _ = Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("Press Enter to continue")
        .allow_empty(true)
        .interact_text();
}

fn get_entry_size(context: &AdbContext, path: &str) -> String {
    let command = format!("stat -c '%s' {} 2>/dev/null", shell_quote(path));

    adb_shell(context, &command)
        .map(|output| output.trim().to_string())
        .unwrap_or_else(|_| "Unknown".to_string())
}

pub fn format_size(size: &str) -> String {
    let Ok(bytes) = size.parse::<u64>() else {
        return size.to_string();
    };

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
        format!("{bytes} bytes")
    }
}
