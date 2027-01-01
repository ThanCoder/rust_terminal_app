use console::style;
use dialoguer::{Select, theme::ColorfulTheme};

use crate::{
    app::adb::{
        app_manager::show_app_manager, cache_manager::cache_manager_main::show_cache_manager,
        device_info::show_device_info, device_manager::show_device_manager, devices::get_devices,
        file_manager::file_manager_main::show_file_manager, shell::show_adb_shell_menu,
        wireless_connect::show_wireless_connect_menu,
    },
    chooser::main_menu::show_main_menu,
};

pub struct AdbContext {
    pub serial: String,
}

pub fn show_adb_main_menu() {
    let devices = get_devices();

    if devices.is_empty() {
        println!("{}", style("No connected devices!").red());
        show_main_menu();
        return;
    }

    let mut selected_dev = &devices[0];

    if devices.len() > 1 {
        // Device Selection
        let selected_index = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("List of devices attached")
            .items(&devices)
            .default(0)
            .interact_opt();

        let selected_index = match selected_index {
            Ok(Some(index)) => index,
            Ok(None) => return,
            Err(e) => {
                eprintln!("Selection error: {e}");
                show_main_menu();
                return;
            }
        };
        selected_dev = &devices[selected_index];
    }

    let context = AdbContext {
        serial: selected_dev.clone(),
    };

    println!("\nSelected Device: {}", style(selected_dev).green().bold());

    // Main Menu
    let items = vec![
        "Device Manager",
        "File Manager",
        "App Manager",
        "Cache Manager",
        "ADB Shell",
        "ADB Wireless Connect",
        "Device Information",
        // "Settings",
        "Exit",
    ];

    loop {
        println!();

        println!("{}", style("╔══════════════════════════════╗").cyan());
        println!("{}", style("║         ADB MANAGER         ║").cyan().bold());
        println!("{}", style("╚══════════════════════════════╝").cyan());

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("Device: {selected_dev}"))
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            Ok(Some(0)) => {
                // println!("Opening Device Manager...");
                show_device_manager(&context);
            }
            Ok(Some(1)) => {
                // println!("Opening File Manager...");
                show_file_manager(&context);
            }
            Ok(Some(2)) => {
                // println!("Opening App Manager...");
                show_app_manager(&context);
            }
            Ok(Some(3)) => {
                // println!("Opening Cache Manager...");
                show_cache_manager(&context);
            }
            Ok(Some(4)) => {
                // println!("Opening ADB Shell...");
                show_adb_shell_menu(&context);
            }
            Ok(Some(5)) => {
                // println!("Opening ADB Wireless...");
                show_wireless_connect_menu();
            }
            Ok(Some(6)) => {
                // println!("Opening Device Information...");
                show_device_info(&context);
            }
            // Ok(Some(7)) => {
            //     println!("Opening Settings...");
            // }
            Ok(Some(7)) | Ok(None) => {
                println!("{}", style("Goodbye!").yellow());
                break;
            }
            Err(e) => {
                eprintln!("Menu error: {e}");
                break;
            }
            _ => unreachable!(),
        }
    }

    show_main_menu();
}
