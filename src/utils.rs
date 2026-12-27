use std::path::Path;
use std::time::Duration;

pub fn auto_time_label(dur: Duration, text: &str) -> String {
    let ms = dur.as_millis();

    match ms {
        0..1000 => format!("${text} {} ms", ms),

        1000..60000 => {
            format!("${text} {:.2} sec", dur.as_secs_f64())
        }

        60000..3600000 => {
            format!("${text} {:.2} min", dur.as_secs_f64() / 60.0)
        }

        _ => {
            format!("${text} {:.2} hr", dur.as_secs_f64() / 3600.0)
        }
    }
}

pub fn folder_size(dir: &Path) -> u64 {
    let mut total_size = 0u64;
    let mut folders = vec![dir.to_path_buf()];

    while let Some(current) = folders.pop() {
        let Ok(entries) = current.read_dir() else {
            continue;
        };

        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if file_type.is_file() {
                if let Ok(metadata) = entry.metadata() {
                    total_size += metadata.len();
                }
            } else if file_type.is_dir() {
                folders.push(entry.path());
            }
        }
    }

    total_size
}

pub fn file_size_label(size: u64) -> String {
    let mut size = size as f64;
    let mut i = 0;
    let pow = 1024.0;
    let lables = vec!["bytes", "KB", "MB", "GB", "TB"];

    while size >= pow && i < lables.len() - 1 {
        size /= pow;
        i += 1;
    }
    format!("{:.2} {}", size, lables[i])
}
