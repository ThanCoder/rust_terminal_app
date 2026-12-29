use console::style;
use dialoguer::{Input, Select, theme::ColorfulTheme};
use std::process::Command;

pub fn show_wireless_connect_menu() {
    loop {
        println!("\n{}", style("WIRELESS ADB MANAGER").cyan().bold());

        let items = vec![
            "Connect via USB -> Wireless (TCP/IP)",
            "Connect to Wireless Device",
            "Disconnect Wireless Device",
            "Back",
        ];

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select Option")
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            Ok(Some(0)) => connect_usb_to_wireless(),
            Ok(Some(1)) => connect_wireless_device(),
            Ok(Some(2)) => disconnect_wireless_device(),
            Ok(Some(3)) | Ok(None) => break,
            Err(error) => {
                eprintln!("Selection error: {error}");
                break;
            }
            _ => {}
        }
    }
}

// USB -> Wireless
fn connect_usb_to_wireless() {
    println!("\n{}", style("USB -> WIRELESS CONNECTION").cyan().bold());

    // Find USB device
    let devices = match get_usb_devices() {
        Ok(devices) if !devices.is_empty() => devices,
        Ok(_) => {
            show_error("No USB device found.");
            pause();
            return;
        }
        Err(error) => {
            show_error(&error);
            pause();
            return;
        }
    };

    let serial = if devices.len() == 1 {
        devices[0].clone()
    } else {
        match Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select USB Device")
            .items(&devices)
            .interact_opt()
        {
            Ok(Some(index)) => devices[index].clone(),
            _ => return,
        }
    };

    println!("Selected Device: {serial}");

    // Get Android IP
    println!("\n{}", style("Detecting IP Address...").yellow());

    let output = Command::new("adb")
        .args(["-s", &serial, "shell", "ip", "route"])
        .output();

    let routes = match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).to_string()
        }
        Ok(output) => {
            show_error(&String::from_utf8_lossy(&output.stderr));
            pause();
            return;
        }
        Err(error) => {
            show_error(&error.to_string());
            pause();
            return;
        }
    };

    let ip = match extract_device_ip(&routes) {
        Some(ip) => ip,
        None => {
            show_error("Could not detect Android IP address.");
            println!("{routes}");
            pause();
            return;
        }
    };

    println!("Detected IP: {}", style(&ip).green());

    // Switch TCP mode
    println!("\n{}", style("Switching to TCP/IP mode...").yellow());

    let output = Command::new("adb")
        .args(["-s", &serial, "tcpip", "5555"])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            println!("{}", style("TCP mode enabled.").green());
        }
        Ok(output) => {
            show_error(&String::from_utf8_lossy(&output.stderr));
            pause();
            return;
        }
        Err(error) => {
            show_error(&error.to_string());
            pause();
            return;
        }
    }

    // Connect wireless
    let address = format!("{ip}:5555");

    println!("\nConnecting to {address}...");

    let output = Command::new("adb").args(["connect", &address]).output();

    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout);

            println!("{stdout}");

            if stdout.contains("connected to") || stdout.contains("already connected to") {
                println!(
                    "\n{}",
                    style("Wireless connection successful!").green().bold()
                );
            } else {
                show_error("Wireless connection failed.");
            }
        }
        Err(error) => show_error(&error.to_string()),
    }

    pause();
}

// Connect using manual IP
fn connect_wireless_device() {
    println!("\n{}", style("CONNECT WIRELESS DEVICE").cyan().bold());

    let address: String = match Input::with_theme(&ColorfulTheme::default())
        .with_prompt("IP Address:Port")
        .default("192.168.1.100:5555".to_string())
        .interact_text()
    {
        Ok(value) => value,
        Err(_) => return,
    };

    if address.trim().is_empty() {
        return;
    }

    let output = Command::new("adb")
        .args(["connect", address.trim()])
        .output();

    match output {
        Ok(output) => {
            println!("{}", String::from_utf8_lossy(&output.stdout));

            if !output.status.success() {
                show_error(&String::from_utf8_lossy(&output.stderr));
            }
        }
        Err(error) => show_error(&error.to_string()),
    }

    pause();
}

// Disconnect wireless device
fn disconnect_wireless_device() {
    println!("\n{}", style("DISCONNECT WIRELESS DEVICE").cyan().bold());

    let address: String = match Input::with_theme(&ColorfulTheme::default())
        .with_prompt("IP Address:Port")
        .interact_text()
    {
        Ok(value) => value,
        Err(_) => return,
    };

    let output = Command::new("adb")
        .args(["disconnect", address.trim()])
        .output();

    match output {
        Ok(output) => println!("{}", String::from_utf8_lossy(&output.stdout)),
        Err(error) => show_error(&error.to_string()),
    }

    pause();
}

// Get USB devices
fn get_usb_devices() -> Result<Vec<String>, String> {
    let output = Command::new("adb")
        .arg("devices")
        .output()
        .map_err(|e| e.to_string())?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);

    let devices = stdout
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();

            let serial = parts.next()?;
            let state = parts.next()?;

            if state == "device" && !serial.contains(':') {
                Some(serial.to_string())
            } else {
                None
            }
        })
        .collect();

    Ok(devices)
}

// Extract IPv4 address from ip route
fn extract_device_ip(routes: &str) -> Option<String> {
    for line in routes.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        if let Some(index) = parts.iter().position(|part| *part == "src") {
            if let Some(ip) = parts.get(index + 1) {
                if ip.starts_with("10.") || ip.starts_with("172.") || ip.starts_with("192.168.") {
                    return Some(ip.to_string());
                }
            }
        }
    }

    None
}

fn show_error(message: &str) {
    println!("{} {}", style("Error:").red().bold(), message);
}

fn pause() {
    let _ = Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("Press Enter to continue")
        .allow_empty(true)
        .interact_text();
}
