use crate::project_cache_cleaner::{info_table::show_info_table, project_scanner::ProjectScanner};
mod project_cache_cleaner;

//Scan time: 1.59s
fn main() {
    let home_dir = "/home/thancoder/projects/dart_plugins";

    let mut s = ProjectScanner::new();
    println!("Loading....");

    show_info_table(&mut s, home_dir.into());

    // show_info(&mut s, PathBuf::from_str(home).unwrap());
    // show_size(&mut s);
}
