use crate::project_cache_cleaner::project_scanner::ProjectScanner;

mod project_cache_cleaner;

//Scan time: 1.59s
fn main() {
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
