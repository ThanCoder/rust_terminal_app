use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::app::project_cache_cleaner::project_info::ProjectInfo;
use crate::app::project_cache_cleaner::scanner::ProjectScanner;

use dialoguer::Select;

use console::style;

pub fn show_project_clean_option(s: &ProjectScanner) {
    let items = vec![
        style("Clean All").red().bold().to_string(),
        style("Interactive Mode").cyan().bold().to_string(),
        style("Clean With Project Index").green().bold().to_string(),
        style("Cancel & Exit").yellow().to_string(),
    ];

    let selection = Select::new()
        .with_prompt(
            style("⚠️ Do you want to clean up these cache folders?")
                .yellow()
                .bold()
                .to_string(),
        )
        .items(&items)
        .default(0)
        .interact();

    let mut all_caches: Vec<&ProjectInfo> = s
        .system_caches
        .iter()
        .chain(s.projects_caches.iter())
        .collect();
    all_caches.sort_by(|a, b| b.size.cmp(&a.size));

    match selection {
        Ok(0) => clean_all(&all_caches),
        Ok(1) => clean_interactive(&all_caches),
        Ok(2) => clean_by_index(&all_caches),
        Ok(3) => println!("{}", style("Cancelled.").yellow()),
        Err(_) => println!("{}", style("Selection cancelled.").red()),
        _ => println!("{}", style("Invalid choice!").red()),
    }
}

fn clean_interactive(all_caches: &[&ProjectInfo]) {
    for (index, project) in all_caches.iter().enumerate() {
        println!(
            "\n{} {} {} ({})",
            style(format!("[{}]", index + 1)).cyan().bold(),
            style(format!("{}/{}", project.parent_name(), project.path_name()),)
                .green()
                .bold(),
            style("-").dim(),
            style(project.size_label()).yellow()
        );

        for cache in &project.cache_folders {
            print!(
                "  {} {} {} ",
                style("Delete").yellow().bold(),
                style(format!("{:?}", cache)).cyan(),
                style("? (y/n):").white()
            );

            io::stdout().flush().unwrap();

            let mut choice = String::new();

            if io::stdin().read_line(&mut choice).is_err() {
                continue;
            }

            if choice.trim().eq_ignore_ascii_case("y") {
                match delete_cache_folder(cache) {
                    Ok(_) => println!("  {}", style("Deleted!").green().bold()),
                    Err(e) => println!("  {} {}", style("Failed:").red().bold(), style(e).red()),
                }
            } else {
                println!("  {}", style("Skipped!").yellow());
            }
        }
    }
}

fn clean_all(all_caches: &[&ProjectInfo]) {
    let mut total = 0;

    for project in all_caches {
        println!(
            "\n{} {}",
            style("Project:").cyan().bold(),
            style(format!("{}/{}", project.parent_name(), project.path_name()),)
                .green()
                .bold()
        );

        for cache in &project.cache_folders {
            print!(
                "  {} {} ... ",
                style("Deleting:").yellow(),
                style(format!("{:?}", cache)).cyan()
            );

            match delete_cache_folder(cache) {
                Ok(_) => {
                    println!("{}", style("Done ✓").green().bold());
                    total += 1;
                }
                Err(e) => {
                    println!("{} {}", style("Failed:").red().bold(), style(e).red());
                }
            }
        }
    }

    println!(
        "\n{} {} {}",
        style("Cleanup completed.").green().bold(),
        style("Deleted:").cyan().bold(),
        style(format!("{} folders", total)).yellow().bold()
    );
}

fn clean_by_index(all_caches: &[&ProjectInfo]) {
    println!(
        "\n{}",
        style("Detected Projects:").cyan().bold().underlined()
    );

    for (i, project) in all_caches.iter().enumerate() {
        println!(
            "{} {} {}",
            style(format!("[{}]", i + 1)).cyan().bold(),
            style(format!("{}/{}", project.parent_name(), project.path_name()),).green(),
            style(format!("- {}", project.size_label())).yellow()
        );
    }

    print!(
        "\n{} ",
        style("Enter project indexes (1,2,3):").yellow().bold()
    );

    io::stdout().flush().unwrap();

    let mut input = String::new();

    if io::stdin().read_line(&mut input).is_err() {
        return;
    }

    for item in input.trim().split(',') {
        let Ok(index) = item.trim().parse::<usize>() else {
            println!(
                "{} {}",
                style("Invalid index:").red().bold(),
                style(item).yellow()
            );
            continue;
        };

        if index == 0 || index > all_caches.len() {
            println!(
                "{} {}",
                style("Project not found:").red().bold(),
                style(index).yellow()
            );
            continue;
        }

        let project = all_caches[index - 1];

        println!(
            "\n{} {}",
            style("Cleaning:").cyan().bold(),
            style(project.name()).green().bold()
        );

        for cache in &project.cache_folders {
            match delete_cache_folder(cache) {
                Ok(_) => println!(
                    "{} {}",
                    style("Deleted:").green().bold(),
                    style(format!("{:?}", cache)).cyan()
                ),
                Err(e) => println!(
                    "{} {:?} ({})",
                    style("Failed:").red().bold(),
                    cache,
                    style(e).red()
                ),
            }
        }
    }
}

fn delete_cache_folder(path: &PathBuf) -> io::Result<()> {
    fs::remove_dir_all(path)?;
    Ok(())
}
