use crate::app::adb::app_main::AdbContext;

use console::style;
use std::process::Command;

pub fn show_device_info(context: &AdbContext) {
    let serial = &context.serial;

    let infos = [
        ("Manufacturer", "ro.product.manufacturer"),
        ("Brand", "ro.product.brand"),
        ("Model", "ro.product.model"),
        ("Device", "ro.product.device"),
        ("Product", "ro.product.name"),
        ("Android Version", "ro.build.version.release"),
        ("SDK Version", "ro.build.version.sdk"),
        ("Build ID", "ro.build.id"),
        ("Build Type", "ro.build.type"),
        ("Security Patch", "ro.build.version.security_patch"),
        ("CPU ABI", "ro.product.cpu.abi"),
        ("Hardware", "ro.hardware"),
        ("Fingerprint", "ro.build.fingerprint"),
    ];

    println!();
    println!("{}", style("DEVICE INFORMATION").cyan().bold());
    println!("{}", style("─".repeat(55)).cyan());

    println!("{:<20} {}", style("Serial").yellow().bold(), serial);

    for (label, prop) in infos {
        let value = get_prop(serial, prop);

        println!("{:<20} {}", style(label).yellow(), value);
    }

    println!("{}", style("─".repeat(55)).cyan());
}

fn get_prop(serial: &str, prop: &str) -> String {
    let output = Command::new("adb")
        .args(["-s", serial, "shell", "getprop", prop])
        .output();

    match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).trim().to_string()
        }
        _ => "-".to_string(),
    }
}
