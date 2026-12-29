use console::style;
use dialoguer::Input;
use dialoguer::theme::ColorfulTheme;
use dialoguer::{Confirm, Select};

use crate::app::adb::AdbContext;

#[derive(Clone, Copy)]
enum AppType {
    All,
    User,
    System,
}

pub fn show_app_manager(context: &AdbContext) {
    let items = [
        "Installed Applications",
        "User Applications",
        "System Applications",
        "Install APK",
        "Search Application",
        "Back",
    ];

    loop {
        println!();

        println!("{}", style("APP MANAGER").cyan().bold());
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
                show_installed_apps(context, AppType::All);
            }

            Ok(Some(1)) => {
                show_installed_apps(context, AppType::User);
            }

            Ok(Some(2)) => {
                show_installed_apps(context, AppType::System);
            }

            Ok(Some(3)) => {
                install_apk(context);
            }

            Ok(Some(4)) => {
                search_app(context);
            }

            Ok(Some(5)) | Ok(None) => break,

            Err(e) => {
                eprintln!("Menu error: {e}");
                break;
            }

            _ => unreachable!(),
        }
    }
}

use std::process::Command;

fn get_installed_apps(context: &AdbContext, app_type: AppType) -> Vec<String> {
    let filter = match app_type {
        AppType::All => "",
        AppType::User => "-3",
        AppType::System => "-s",
    };

    let output = if filter.is_empty() {
        Command::new("adb")
            .args(["-s", &context.serial, "shell", "pm", "list", "packages"])
            .output()
    } else {
        Command::new("adb")
            .args([
                "-s",
                &context.serial,
                "shell",
                "pm",
                "list",
                "packages",
                filter,
            ])
            .output()
    };

    let Ok(output) = output else {
        return Vec::new();
    };

    if !output.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.trim().strip_prefix("package:").map(str::to_string))
        .collect()
}

fn show_installed_apps(context: &AdbContext, app_type: AppType) {
    let apps = get_installed_apps(context, app_type);

    if apps.is_empty() {
        println!("{}", style("No applications found!").red());
        return;
    }

    let selected = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(format!("Installed Applications ({})", apps.len()))
        .items(&apps)
        .default(0)
        .interact_opt();

    let Ok(Some(index)) = selected else {
        return;
    };

    show_app_actions(context, &apps[index]);
}

fn show_app_actions(context: &AdbContext, package: &str) {
    let items = [
        "App Information",
        "Launch App",
        "Force Stop",
        "Clear App Data",
        "Uninstall",
        "Back",
    ];

    loop {
        println!();
        println!("Package: {}", style(package).green().bold());

        let selection = Select::new()
            .with_prompt("Application Actions")
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            Ok(Some(0)) => app_info(context, package),
            Ok(Some(1)) => launch_app(context, package),
            Ok(Some(2)) => force_stop(context, package),
            Ok(Some(3)) => clear_app_data(context, package),
            Ok(Some(4)) => uninstall_app(context, package),
            Ok(Some(5)) | Ok(None) => break,
            Err(e) => {
                eprintln!("Menu error: {e}");
                break;
            }
            _ => unreachable!(),
        }
    }
}

fn app_info(context: &AdbContext, package: &str) {
    let output = Command::new("adb")
        .args([
            "-s",
            &context.serial,
            "shell",
            "dumpsys",
            "package",
            package,
        ])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("APP INFORMATION").cyan().bold());
            println!("{}", String::from_utf8_lossy(&output.stdout));
        }
        _ => println!("{}", style("Unable to get app information!").red()),
    }
}
fn launch_app(context: &AdbContext, package: &str) {
    let output = Command::new("adb")
        .args([
            "-s",
            &context.serial,
            "shell",
            "monkey",
            "-p",
            package,
            "-c",
            "android.intent.category.LAUNCHER",
            "1",
        ])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("App launched!").green());
        }
        _ => println!("{}", style("Unable to launch app!").red()),
    }
}

fn force_stop(context: &AdbContext, package: &str) {
    let output = Command::new("adb")
        .args(["-s", &context.serial, "shell", "am", "force-stop", package])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("App stopped!").green());
        }
        _ => println!("{}", style("Force stop failed!").red()),
    }
}
fn clear_app_data(context: &AdbContext, package: &str) {
    let confirmed = Confirm::new()
        .with_prompt(format!("Clear all data for {package}?"))
        .default(false)
        .interact();

    if !matches!(confirmed, Ok(true)) {
        return;
    }

    let output = Command::new("adb")
        .args(["-s", &context.serial, "shell", "pm", "clear", package])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("App data cleared!").green());
        }
        _ => println!("{}", style("Clear data failed!").red()),
    }
}

fn uninstall_app(context: &AdbContext, package: &str) {
    let confirmed = Confirm::new()
        .with_prompt(format!("Uninstall {package}?"))
        .default(false)
        .interact();

    if !matches!(confirmed, Ok(true)) {
        return;
    }

    let output = Command::new("adb")
        .args(["-s", &context.serial, "uninstall", package])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("App uninstalled!").green());
        }
        _ => println!("{}", style("Uninstall failed!").red()),
    }
}

fn search_app(context: &AdbContext) {
    let query: String = match Input::new().with_prompt("Package name").interact_text() {
        Ok(value) => value,
        Err(_) => return,
    };

    let apps = get_installed_apps(context, AppType::All);

    let filtered: Vec<String> = apps
        .into_iter()
        .filter(|app| app.to_lowercase().contains(&query.to_lowercase()))
        .collect();

    if filtered.is_empty() {
        println!("{}", style("No matching applications!").yellow());
        return;
    }

    let selected = Select::new()
        .with_prompt("Search Results")
        .items(&filtered)
        .interact_opt();

    if let Ok(Some(index)) = selected {
        show_app_actions(context, &filtered[index]);
    }
}

fn install_apk(context: &AdbContext) {
    let path: String = match Input::new().with_prompt("APK file path").interact_text() {
        Ok(value) => value,
        Err(_) => return,
    };

    let output = Command::new("adb")
        .args(["-s", &context.serial, "install", &path])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("APK installed successfully!").green());
        }
        Ok(output) => {
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        }
        Err(e) => {
            eprintln!("ADB Error: {e}");
        }
    }
}
