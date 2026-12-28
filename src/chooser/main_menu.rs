use crate::chooser::project_cleaner_menu::project_cleaner_menu;

use console::style;
use dialoguer::Select;

pub fn show_main_menu() {
    let items = vec![
        style("🧹 Clean Project Cache").green().bold().to_string(),
        style("🚪 Exit").red().bold().to_string(),
    ];

    let selection = Select::new()
        .with_prompt(style("Choose an Action?").cyan().bold().to_string())
        .items(&items)
        .default(0)
        .interact()
        .unwrap();

    match selection {
        0 => project_cleaner_menu(),
        1 => println!("{}", style("Goodbye!").yellow().bold()),
        _ => unreachable!(),
    }
}
