use dialoguer::Select;

use crate::chooser::project_cleaner_menu::project_cleaner_menu;

pub fn show_main_menu() {
    let items = vec!["Clean cache", "Exit"];

    let selection = Select::new()
        .with_prompt("Choose an action")
        .items(&items)
        .default(0)
        .interact()
        .unwrap();

    match selection {
        0 => project_cleaner_menu(),
        _ => println!("Selected: {}", items[selection]),
    }
    // Ok(())
}
