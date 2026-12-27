use crate::app::project_cache_cleaner::scanner::ProjectScanner;

pub fn project_cleaner_menu() {
    let home_dir = match home::home_dir() {
        Some(home) => home,
        None => panic!("Home Path Get Error!"),
    };
    let project_home = home_dir.join("projects");
    println!("System Root Path: {:#?}", home_dir);
    println!("Project Root Path: {:#?}", project_home);

    let mut ps = ProjectScanner::new();
    ps.show_info_table(home_dir.into(), project_home);
    // scan_pro();
}
