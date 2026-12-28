use std::{path::PathBuf, time::Instant};

use tabled::{
    Table, Tabled,
    settings::{Color, Modify, object::Columns},
};

use terminal_app_rs::utils::file_size_label;

use crate::app::project_cache_cleaner::{
    project_cache_clean_utils::show_project_clean_option,
    scanner::{CacheScanType, ProjectScanner},
};

#[derive(Tabled)]
struct PTable {
    index: String,
    name: String,
    p_type: String,
    path: String,
    size: String,
}

use console::style;

pub fn show_info_table(
    s: &mut ProjectScanner,
    root_home: PathBuf,
    project_home: PathBuf,
    cache_scan_type: CacheScanType,
) {
    let start = Instant::now();

    match cache_scan_type {
        CacheScanType::All => {
            show_system_scanner_type(s);
            show_project_scanner_types(s);
        }
        CacheScanType::Project => show_project_scanner_types(s),
        CacheScanType::System => show_system_scanner_type(s),
    }

    // Scan
    println!("\n{}", style("Scanning caches...").cyan().bold());

    s.scan(root_home, project_home, cache_scan_type);

    let elapsed = start.elapsed();

    // Build table
    let mut data: Vec<PTable> = vec![];

    s.projects_caches.sort_by(|a, b| b.size.cmp(&a.size));
    s.system_caches.sort_by(|a, b| b.size.cmp(&a.size));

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

    for p in &s.projects_caches {
        data.push(PTable {
            index: i.to_string(),
            name: "Project Cache".to_string(),
            path: format!("{}/{}", p.parent_name(), p.path_name()),
            p_type: p.p_type.to_string(),
            size: p.size_label(),
        });

        i += 1;
    }

    println!(
        "\n{}",
        style("Cache Scan Results").cyan().bold().underlined()
    );

    // Print table
    // let tb = Table::new(data);
    let mut tb = Table::new(data);

    tb.with(Modify::new(Columns::one(1)).with(Color::FG_CYAN));
    tb.with(Modify::new(Columns::one(4)).with(Color::FG_YELLOW));

    print!("{tb}");

    // Calculate total size
    let total = s
        .projects_caches
        .iter()
        .chain(s.system_caches.iter())
        .fold(0, |prev, e| prev + e.size);

    // Summary
    println!("\n{}", style("Scan Summary").cyan().bold().underlined());

    println!(
        "{} {}",
        style("Scan completed!").green().bold(),
        style("✓").green()
    );

    println!(
        "{} {}",
        style("Found projects:").white().bold(),
        style(s.projects_caches.len() + s.system_caches.len())
            .yellow()
            .bold()
    );

    println!(
        "{} {}",
        style("Projects Total Size:").white().bold(),
        style(file_size_label(total)).yellow().bold()
    );

    println!(
        "{} {:.2?}",
        style("Scan time:").white().bold(),
        style(elapsed).cyan()
    );

    show_project_clean_option(s);
}

fn show_system_scanner_type(s: &ProjectScanner) {
    if s.system_scanners.is_empty() {
        return;
    }

    let val = s
        .system_scanners
        .iter()
        .map(|e| {
            style(format!("[{}]", e.project_type()))
                .cyan()
                .bold()
                .to_string()
        })
        .collect::<Vec<String>>()
        .join(", ");

    println!(
        "\n{} {}",
        style("System Will Scanning!").yellow().bold(),
        val
    );
}

fn show_project_scanner_types(s: &ProjectScanner) {
    if s.project_scanners.is_empty() {
        return;
    }

    let val = s
        .project_scanners
        .iter()
        .map(|e| {
            style(format!("[{}]", e.project_type()))
                .green()
                .bold()
                .to_string()
        })
        .collect::<Vec<String>>()
        .join(", ");

    println!(
        "{} {}",
        style("Projects Will Scanning!").yellow().bold(),
        val
    );
}
