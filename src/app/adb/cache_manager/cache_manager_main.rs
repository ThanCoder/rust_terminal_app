use console::style;
use dialoguer::{Select, theme::ColorfulTheme};

use crate::app::adb::{
    AdbContext,
    cache_manager::{cache_info::*, cleaner::*, scanner::*, storage::*},
};

pub fn show_cache_manager(context: &AdbContext) {
    let items = vec![
        // Cache Scanning
        "Scan All App Cache",
        "Scan User App Cache",
        "Scan System App Cache",
        "Scan External Cache",
        // Cache Information
        "View Cache Details",
        "View Largest Cache",
        "View Cache Summary",
        "Search App Cache",
        // Cache Cleaning
        "Clean Selected Cache",
        "Clean All Available Cache",
        "Clean User App Cache",
        "Clean System App Cache",
        "Clean External Cache",
        // Android System
        "Android System Cache Trim",
        "Analyze Storage Usage",
        "View Storage Information",
        // Other
        "Refresh",
        "Back",
    ];

    loop {
        println!();

        println!(
            "{}",
            style("╔══════════════════════════════════╗").cyan().bold()
        );
        println!(
            "{}",
            style("║          CACHE MANAGER          ║").cyan().bold()
        );
        println!(
            "{}",
            style("╚══════════════════════════════════╝").cyan().bold()
        );

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt(format!("Device: {}", context.serial))
            .items(&items)
            .default(0)
            .interact_opt();

        match selection {
            // Cache Scanning
            Ok(Some(0)) => {
                scan_all_app_cache(context);
            }
            Ok(Some(1)) => {
                scan_user_app_cache(context);
            }
            Ok(Some(2)) => {
                scan_system_app_cache(context);
            }
            Ok(Some(3)) => {
                scan_external_cache(context);
            }

            // Cache Information
            Ok(Some(4)) => {
                show_cache_details(context);
            }
            Ok(Some(5)) => {
                show_largest_cache(context);
            }
            Ok(Some(6)) => {
                show_cache_summary(context);
            }
            Ok(Some(7)) => {
                search_app_cache(context);
            }

            // Cache Cleaning
            Ok(Some(8)) => {
                clean_selected_cache(context);
            }
            Ok(Some(9)) => {
                clean_all_available_cache(context);
            }
            Ok(Some(10)) => {
                clean_user_app_cache(context);
            }
            Ok(Some(11)) => {
                clean_system_app_cache(context);
            }
            Ok(Some(12)) => {
                clean_external_cache(context);
            }

            // Android System
            Ok(Some(13)) => {
                trim_system_cache(context);
            }
            Ok(Some(14)) => {
                analyze_storage_usage(context);
            }
            Ok(Some(15)) => {
                show_storage_information(context);
            }

            // Other
            Ok(Some(16)) => continue,

            Ok(Some(17)) | Ok(None) => break,

            Err(e) => {
                eprintln!("Cache Manager Error: {e}");
                break;
            }

            _ => unreachable!(),
        }
    }
}
