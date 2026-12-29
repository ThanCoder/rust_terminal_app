use console::style;
use dialoguer::{Select, theme::ColorfulTheme};

use crate::app::adb::{
    AdbContext,
    file_manager::{browse::*, file_info::*, file_operations::*, transfer::*},
};

pub fn show_file_manager(context: &AdbContext) {
    let items = vec![
        // Browse
        "Browse Files",
        "Browse Internal Storage",
        "Browse SD Card",
        // File Operations
        "Search Files",
        "Create File",
        "Create Directory",
        "Rename File",
        "Copy File",
        "Move File",
        "Delete File",
        // Transfer
        "Push File (PC -> Android)",
        "Pull File (Android -> PC)",
        // Information
        "File Information",
        "Storage Information",
        // Other
        "Refresh",
        "Back",
    ];

    loop {
        println!();

        println!(
            "{}",
            style("╔══════════════════════════════════╗").cyan().bold()
        );

        println!(
            "{}",
            style("║           FILE MANAGER          ║").cyan().bold()
        );

        println!(
            "{}",
            style("╚══════════════════════════════════╝").cyan().bold()
        );

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("Device: {}", context.serial))
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            // Browse
            Ok(Some(0)) => {
                browse_files(context);
            }
            Ok(Some(1)) => {
                browse_directory(context, "/sdcard");
            }
            Ok(Some(2)) => {
                browse_sd_card(context);
            }

            // File Operations
            Ok(Some(3)) => {
                search_files(context);
            }
            Ok(Some(4)) => {
                create_file(context);
            }
            Ok(Some(5)) => {
                create_directory(context);
            }
            Ok(Some(6)) => {
                rename_file(context);
            }
            Ok(Some(7)) => {
                copy_file(context);
            }
            Ok(Some(8)) => {
                move_file(context);
            }
            Ok(Some(9)) => {
                delete_file(context);
            }

            // Transfer
            Ok(Some(10)) => {
                push_file(context, "/storage/emulated/0/");
            }
            Ok(Some(11)) => {
                pull_file(context, "/storage/emulated/0/");
            }

            // Information
            Ok(Some(12)) => {
                show_file_information(context);
            }
            Ok(Some(13)) => {
                show_storage_information(context);
            }

            // Other
            Ok(Some(14)) => continue,

            Ok(Some(15)) | Ok(None) => break,

            Err(e) => {
                eprintln!("File Manager Error: {e}");
                break;
            }

            _ => unreachable!(),
        }
    }
}

// ─────────────────────────────────────
// Placeholder Functions
// ─────────────────────────────────────
