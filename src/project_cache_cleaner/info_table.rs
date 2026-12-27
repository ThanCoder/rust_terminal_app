use std::{path::PathBuf, time::Instant};

use tabled::{Table, Tabled};
use terminal_rc::utils::file_size_label;

use crate::project_cache_cleaner::project_scanner::ProjectScanner;

#[derive(Tabled)]
struct PTable {
    index: String,
    name: String,
    project_type: String,
    path: String,
    size: String,
}

pub fn show_info_table(s: &mut ProjectScanner, home_dir: PathBuf, project_home: PathBuf) {
    let start = Instant::now();

    show_system_scanner_type(s);
    show_scanner_types(s);
    // scanner types

    s.scan_system_cache(home_dir);
    s.scan_project_cache(project_home);
    // s.scan_with_thread(home_dir);

    let elapsed = start.elapsed();
    let mut data: Vec<PTable> = vec![];
    s.projects.sort_by(|a, b| a.size.cmp(&b.size));

    let mut i = 1;
    for p in &s.projects {
        // println!("Project Name: {:?}", p.name());
        // println!("Project Type: {:?}", p.p_type);
        // println!("Project Path: {:?}", p.home_dir);
        // println!("Project Size: {:?}", p.size_label());
        data.push(PTable {
            index: i.to_string(),
            name: p.name(),
            path: format!("{}/{}", p.parent_name(), p.path_name()),
            project_type: p.p_type.as_string().to_string(),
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
        .map(|e| format!("[{}]", e.project_type().as_string()))
        .collect::<Vec<String>>()
        .join(",");

    println!("Projects Will Scanning! {}", val);
}
