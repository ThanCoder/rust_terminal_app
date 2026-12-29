use console::style;
use dialoguer::{Input, Select, theme::ColorfulTheme};
use std::process::Command;

use crate::app::adb::AdbContext;

pub fn show_adb_shell_menu(context: &AdbContext) {
    loop {
        println!("\n{}", style("ADB SHELL").cyan().bold());
        println!("Device: {}", style(&context.serial).green());

        let items = vec![
            "Interactive Shell",
            "Execute Shell Command",
            "Device Information",
            "Network Information",
            "Storage Information",
            "Process Manager",
            "Package Commands",
            "Back",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select Option")
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            Ok(Some(0)) => interactive_shell(context),
            Ok(Some(1)) => execute_shell_command(context),
            Ok(Some(2)) => device_information(context),
            Ok(Some(3)) => network_information(context),
            Ok(Some(4)) => storage_information(context),
            Ok(Some(5)) => process_manager(context),
            Ok(Some(6)) => package_commands(context),
            Ok(Some(7)) | Ok(None) => break,
            Err(error) => {
                eprintln!("Selection error: {error}");
                break;
            }
            _ => {}
        }
    }
}

// Interactive Shell
fn interactive_shell(context: &AdbContext) {
    println!("\n{}", style("INTERACTIVE ADB SHELL").cyan().bold());
    println!("Type 'exit' to leave the shell.\n");

    let status = Command::new("adb")
        .args(["-s", &context.serial, "shell"])
        .status();

    match status {
        Ok(status) if status.success() => {}
        Ok(status) => {
            show_error(&format!("Shell exited with status: {status}"));
        }
        Err(error) => show_error(&error.to_string()),
    }

    pause();
}

// Execute Single Command
fn execute_shell_command(context: &AdbContext) {
    println!("\n{}", style("EXECUTE SHELL COMMAND").cyan().bold());

    let command = match Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("ADB Shell Command")
        .allow_empty(true)
        .interact_text()
    {
        Ok(command) => command,
        Err(_) => return,
    };

    if command.trim().is_empty() {
        return;
    }

    println!();

    let status = Command::new("adb")
        .args(["-s", &context.serial, "shell", &command])
        .status();

    match status {
        Ok(status) if status.success() => {
            println!("\n{}", style("Command completed.").green());
        }
        Ok(status) => {
            show_error(&format!("Command exited with status: {status}"));
        }
        Err(error) => show_error(&error.to_string()),
    }

    pause();
}

// Device Information
fn device_information(context: &AdbContext) {
    run_command(context, "getprop");
}

// Network Information
fn network_information(context: &AdbContext) {
    run_command(context, "ip addr");
}

// Storage Information
fn storage_information(context: &AdbContext) {
    run_command(context, "df -h");
}

// Process Manager
fn process_manager(context: &AdbContext) {
    run_command(context, "ps -A");
}

// Package Commands
fn package_commands(context: &AdbContext) {
    loop {
        let items = vec![
            "List All Packages",
            "List Third-party Packages",
            "List System Packages",
            "Back",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Package Commands")
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            Ok(Some(0)) => run_command(context, "pm list packages"),
            Ok(Some(1)) => run_command(context, "pm list packages -3"),
            Ok(Some(2)) => run_command(context, "pm list packages -s"),
            Ok(Some(3)) | Ok(None) => break,
            Err(_) => break,
            _ => {}
        }
    }
}

// Common Command Runner
fn run_command(context: &AdbContext, command: &str) {
    println!("\n$ {command}\n");

    let status = Command::new("adb")
        .args(["-s", &context.serial, "shell", command])
        .status();

    match status {
        Ok(status) if status.success() => {}
        Ok(status) => {
            show_error(&format!("Command exited with status: {status}"));
        }
        Err(error) => show_error(&error.to_string()),
    }

    pause();
}

fn show_error(message: &str) {
    println!("{} {message}", style("Error:").red().bold());
}

fn pause() {
    let _ = Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("Press Enter to continue")
        .allow_empty(true)
        .interact_text();
}
