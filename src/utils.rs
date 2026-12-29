use rayon::prelude::*;
use std::path::Path;
use std::time::Duration;

pub fn folder_size(dir: &Path, use_thread: bool) -> u64 {
    let Ok(entries) = dir.read_dir() else {
        return 0;
    };
    if !use_thread {
        return entries
            .flatten()
            .map(|entry| {
                let Ok(file_type) = entry.file_type() else {
                    return 0;
                };

                if file_type.is_file() {
                    entry.metadata().map_or(0, |m| m.len())
                } else if file_type.is_dir() {
                    folder_size(&entry.path(), use_thread)
                } else {
                    0
                }
            })
            .sum();
    }

    entries
        .flatten()
        .par_bridge()
        .map(|entry| {
            let Ok(file_type) = entry.file_type() else {
                return 0;
            };

            if file_type.is_file() {
                entry.metadata().map_or(0, |m| m.len())
            } else if file_type.is_dir() {
                folder_size(&entry.path(), use_thread)
            } else {
                0
            }
        })
        .sum()
}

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
