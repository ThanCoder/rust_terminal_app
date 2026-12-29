use console::style;
use dialoguer::{Confirm, Select, theme::ColorfulTheme};
use std::process::Command;

use crate::app::adb::{AdbContext, device_info::show_device_info};

pub fn show_device_manager(context: &AdbContext) {
    let items = [
        "Device Information",
        "Refresh Device Status",
        "Reboot System",
        "Reboot Recovery",
        "Reboot Bootloader",
        "Power Off",
        "Back",
    ];

    loop {
        println!();

        println!("{}", style("DEVICE MANAGER").cyan().bold());
        println!("{}", style("─".repeat(35)).cyan());

        println!(
            "{} {}",
            style("Device:").yellow(),
            style(&context.serial).green().bold()
        );

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select an option")
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            Ok(Some(0)) => {
                show_device_info(context);
            }

            Ok(Some(1)) => {
                refresh_device(context);
            }

            Ok(Some(2)) => {
                reboot_device(context, "system");
            }

            Ok(Some(3)) => {
                reboot_device(context, "recovery");
            }

            Ok(Some(4)) => {
                reboot_device(context, "bootloader");
            }

            Ok(Some(5)) => {
                power_off_device(context);
            }

            Ok(Some(6)) | Ok(None) => {
                break;
            }

            Err(e) => {
                eprintln!("Menu error: {e}");
                break;
            }

            _ => unreachable!(),
        }
    }
}

fn reboot_device(context: &AdbContext, mode: &str) {
    let confirmed = Confirm::new()
        .with_prompt(format!("Reboot device into {mode}?"))
        .default(false)
        .interact();

    if !matches!(confirmed, Ok(true)) {
        return;
    }

    let output = Command::new("adb")
        .args(["-s", &context.serial, "reboot", mode])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style(format!("Rebooting into {mode}...")).green());
        }

        Ok(output) => {
            eprintln!("{}", style(String::from_utf8_lossy(&output.stderr)).red());
        }

        Err(e) => {
            eprintln!("ADB Error: {e}");
        }
    }
}

fn power_off_device(context: &AdbContext) {
    let confirmed = Confirm::new()
        .with_prompt("Are you sure you want to power off?")
        .default(false)
        .interact();

    if !matches!(confirmed, Ok(true)) {
        return;
    }

    let output = Command::new("adb")
        .args(["-s", &context.serial, "shell", "reboot", "-p"])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("Powering off...").yellow());
        }

        Ok(output) => {
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        }

        Err(e) => {
            eprintln!("ADB Error: {e}");
        }
    }
}

fn refresh_device(context: &AdbContext) {
    let output = Command::new("adb")
        .args(["-s", &context.serial, "get-state"])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            let state = String::from_utf8_lossy(&output.stdout).trim().to_string();

            println!("Device Status: {}", style(state).green().bold());
        }

        Ok(output) => {
            println!(
                "Device unavailable: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }

        Err(e) => {
            eprintln!("ADB Error: {e}");
        }
    }
}
