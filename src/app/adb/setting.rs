// pub fn show_settings_menu() {
//     loop {
//         let items = vec![
//             "ADB Configuration",
//             "Device Settings",
//             "File Manager Settings",
//             "Appearance",
//             "Safety & Confirmation",
//             "Command History",
//             "About",
//             "Back",
//         ];

//         let selection = Select::with_theme(&ColorfulTheme::default())
//             .with_prompt("Settings")
//             .items(&items)
//             .default(0)
//             .interact_opt();

//         match selection {
//             Ok(Some(0)) => show_adb_settings(),
//             Ok(Some(1)) => show_device_settings(),
//             Ok(Some(2)) => show_file_manager_settings(),
//             Ok(Some(3)) => show_appearance_settings(),
//             Ok(Some(4)) => show_safety_settings(),
//             Ok(Some(5)) => show_command_history(),
//             Ok(Some(6)) => show_about(),
//             Ok(Some(7)) | Ok(None) => break,
//             Err(_) => break,
//             _ => {}
//         }
//     }
// }
