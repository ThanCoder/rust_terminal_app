use dialoguer::MultiSelect;

use crate::{
    app::project_cache_cleaner::{
        info_table::show_info_table,
        scanner::{CacheScanType, ProjectScanner},
    },
    chooser::main_menu::show_main_menu,
};
use console::style;

pub fn show_project_cleaner_main_menu() {
    let items = vec![
        style("System Cache").cyan().bold().to_string(),
        style("Project Cache").green().bold().to_string(),
    ];

    let selection = MultiSelect::new()
        .with_prompt(style("Choose Scan Caches?").yellow().bold().to_string())
        .items(&items)
        .defaults(&[true, true])
        .interact()
        .unwrap();

    if selection.is_empty() {
        println!("{}", style("No cache selected!").yellow());
        show_main_menu();
        return;
    }

    let scan_type = if selection.len() == items.len() {
        CacheScanType::All
    } else if selection.contains(&0) {
        CacheScanType::System
    } else {
        CacheScanType::Project
    };

    scan_cache(scan_type);
}
fn scan_cache(cache_type: CacheScanType) {
    let home_dir = match home::home_dir() {
        Some(home) => home,
        None => {
            eprintln!("{}", style("Home Path Get Error!").red().bold());
            return;
        }
    };

    let project_home = home_dir.join("projects");

    println!(
        "{} {:#?}",
        style("System Root Path:").cyan().bold(),
        home_dir
    );

    println!(
        "{} {:#?}",
        style("Project Root Path:").green().bold(),
        project_home
    );

    let mut ps = ProjectScanner::new();

    show_info_table(&mut ps, home_dir, project_home, cache_type);

    show_main_menu();
}
