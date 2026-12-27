use crate::project_cache_cleaner::project_scanner::ProjectScanner;

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

pub fn show_project_clean_option(s: &ProjectScanner) {
    println!(
        r#"
⚠️  Do you want to clean up these cache folders?

 [1] Clean All
 [2] Interactive Mode
 [3] Clean With Project Index
 [4] Cancel & Exit
"#
    );

    print!("👉 Enter your choice: ");
    io::stdout().flush().unwrap();

    let mut choice = String::new();

    if io::stdin().read_line(&mut choice).is_err() {
        return;
    }

    match choice.trim() {
        "1" => clean_all(s),
        "2" => clean_interactive(s),
        "3" => clean_by_index(s),
        "4" => println!("Cancelled."),
        _ => println!("Invalid choice!"),
    }
}

fn clean_interactive(s: &ProjectScanner) {
    for (index, project) in s.projects.iter().enumerate() {
        println!(
            "\n[{}] {} ({})",
            index + 1,
            project.name(),
            project.size_label()
        );

        for cache in &project.cache_folders {
            print!("  Delete {:?}? (y/n): ", cache);
            io::stdout().flush().unwrap();

            let mut choice = String::new();

            if io::stdin().read_line(&mut choice).is_err() {
                continue;
            }

            if choice.trim().eq_ignore_ascii_case("y") {
                match delete_cache_folder(cache) {
                    Ok(_) => println!("  Deleted!"),
                    Err(e) => println!("  Failed: {}", e),
                }
            } else {
                println!("  Skipped!");
            }
        }
    }
}

fn delete_cache_folder(path: &PathBuf) -> io::Result<()> {
    fs::remove_dir_all(path)?;

    Ok(())
}

fn clean_all(s: &ProjectScanner) {
    let mut total = 0;

    for project in &s.projects {
        println!("\nProject: {}", project.name());

        for cache in &project.cache_folders {
            print!("  Deleting: {:?} ... ", cache);

            match delete_cache_folder(cache) {
                Ok(_) => {
                    println!("Done");
                    total += 1;
                }
                Err(e) => {
                    println!("Failed ({})", e);
                }
            }
        }
    }

    println!("\nCleanup completed. Deleted: {} folders", total);
}

fn clean_by_index(s: &ProjectScanner) {
    println!("\nDetected Projects:");

    for (i, project) in s.projects.iter().enumerate() {
        println!("[{}] {} - {}", i + 1, project.name(), project.size_label());
    }

    print!("\nEnter project indexes (1,2,3): ");
    io::stdout().flush().unwrap();

    let mut input = String::new();

    if io::stdin().read_line(&mut input).is_err() {
        return;
    }

    for item in input.trim().split(',') {
        let Ok(index) = item.trim().parse::<usize>() else {
            println!("Invalid index: {}", item);
            continue;
        };

        if index == 0 || index > s.projects.len() {
            println!("Project not found: {}", index);
            continue;
        }

        let project = &s.projects[index - 1];

        println!("\nCleaning: {}", project.name());

        for cache in &project.cache_folders {
            match delete_cache_folder(cache) {
                Ok(_) => println!("Deleted: {:?}", cache),
                Err(e) => println!("Failed: {:?} ({})", cache, e),
            }
        }
    }
}
