use std::process::Command;

pub fn get_devices() -> Vec<String> {
    let output = Command::new("adb").args(["devices"]).output();

    let Ok(output) = output else {
        return Vec::new();
    };

    if !output.status.success() {
        return Vec::new();
    }

    String::from_utf8_lossy(&output.stdout)
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut parts = line.split_whitespace();

            let serial = parts.next()?;
            let state = parts.next()?;

            if state == "device" {
                Some(serial.to_string())
            } else {
                None
            }
        })
        .collect()
}
