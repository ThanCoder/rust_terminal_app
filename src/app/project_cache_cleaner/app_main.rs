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
        style("Use Scan Thread").cyan().bold().to_string(),
        style("System Cache").cyan().bold().to_string(),
        style("Project Cache").green().bold().to_string(),
    ];

    let selection = MultiSelect::new()
        .with_prompt(style("Choose Scan Caches?").yellow().bold().to_string())
        .items(&items)
        .defaults(&[true, true, true])
        .interact()
        .unwrap();

    if selection.is_empty() {
        println!("{}", style("No cache selected!").yellow());
        show_main_menu();
        return;
    }
    if !selection.contains(&1) && !selection.contains(&2) {
        println!("{}", style("No cache selected!").yellow());
        show_main_menu();
        return;
    }
    let use_thread = selection.contains(&0);
    let mut scan_type: CacheScanType = CacheScanType::All;

    if selection.contains(&1) && selection.contains(&2) {
        scan_type = CacheScanType::All
    } else {
        if selection.contains(&1) {
            scan_type = CacheScanType::System
        } else if selection.contains(&2) {
            scan_type = CacheScanType::Project
        }
    }
    // println!(
    //     "{:?} - {:#?} - use_thread {}",
    //     selection, scan_type, use_thread
    // );

    scan_cache(scan_type, use_thread);
}
fn scan_cache(cache_type: CacheScanType, use_thread: bool) {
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
    ps.set_use_thread(use_thread);

    show_info_table(&mut ps, home_dir, project_home, cache_type);

    show_main_menu();
}
