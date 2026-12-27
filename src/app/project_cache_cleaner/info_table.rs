use std::{path::PathBuf, time::Instant};

use tabled::{Table, Tabled};
use terminal_rc::utils::file_size_label;

use crate::app::project_cache_cleaner::scanner::ProjectScanner;

#[derive(Tabled)]
struct PTable {
    index: String,
    name: String,
    p_type: String,
    path: String,
    size: String,
}

pub fn show_info_table(s: &mut ProjectScanner, root_home: PathBuf, project_home: PathBuf) {
    let start = Instant::now();

    show_system_scanner_type(s);
    show_scanner_types(s);
    // scanner types

    s.scan(root_home, project_home);

    // s.scan_with_thread(home_dir);

    let elapsed = start.elapsed();
    let mut data: Vec<PTable> = vec![];
    s.projects.sort_by(|a, b| a.size.cmp(&b.size));

    let mut i = 1;
    for p in &s.system_caches {
        data.push(PTable {
            index: i.to_string(),
            name: "System Cache".to_string(),
            path: format!("{}/{}", p.parent_name(), p.path_name()),
            p_type: p.p_type.to_string(),
            size: p.size_label(),
        });
        i += 1;
    }
    for p in &s.projects {
        data.push(PTable {
            index: i.to_string(),
            name: "Project Cache".to_string(),
            path: format!("{}/{}", p.parent_name(), p.path_name()),
            p_type: p.p_type.to_string(),
            size: p.size_label(),
        });
        i += 1;
    }

    let tb = Table::new(data);
    print!("{tb}");

    let total = s.projects.iter().fold(0, |prev, e| {
        let mut all = prev;
        all += e.size;
        all
    });
    println!("\nScan completed!");
    println!("Found projects: {}", s.projects.len());
    println!("Projects Total Size: {}", file_size_label(total));
    println!("Scan time: {:.2?}", elapsed);
}

fn show_system_scanner_type(s: &ProjectScanner) {
    if s.system_scanners.is_empty() {
        return;
    }
    let val = s
        .system_scanners
        .iter()
        .map(|e| format!("[{}]", e.project_type()))
        .collect::<Vec<String>>()
        .join(",");
    println!("\nSystem Will Scanning! {}", val);
}

fn show_scanner_types(s: &ProjectScanner) {
    if s.project_scanners.is_empty() {
        return;
    }
    let val = s
        .project_scanners
        .iter()
        .map(|e| format!("[{}]", e.project_type()))
        .collect::<Vec<String>>()
        .join(",");

    println!("Projects Will Scanning! {}", val);
}
