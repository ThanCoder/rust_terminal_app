use crate::app::{
    adb::app_main::show_adb_main_menu,
    project_cache_cleaner::app_main::show_project_cleaner_main_menu,
};

use console::style;
use dialoguer::Select;

pub fn show_main_menu() {
    let items = vec![
        style("🧹 Clean Project Cache").green().bold().to_string(),
        style("   ADB Manager").green().bold().to_string(),
        style("🚪 Exit").red().bold().to_string(),
    ];

    let selection = Select::new()
        .with_prompt(style("Choose an Action?").cyan().bold().to_string())
        .items(&items)
        .default(0)
        .interact()
        .unwrap();

    match selection {
        0 => show_project_cleaner_main_menu(),
        1 => show_adb_main_menu(),
        2 => println!("{}", style("Goodbye!").yellow().bold()),
        _ => unreachable!(),
    }
}
