use std::path::PathBuf;

use terminal_app_rs::utils::file_size_label;

#[derive(Debug, Clone)]
pub struct ProjectInfo {
    pub p_type: &'static str,
    pub home_dir: PathBuf,
    #[warn(dead_code)]
    pub cache_folders: Vec<PathBuf>,
    pub size: u64,
}

impl ProjectInfo {
    // pub fn path(&self) -> String {
    //     self.home_dir.to_str().unwrap().to_string()
    // }
    pub fn path_name(&self) -> String {
        self.home_dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string()
    }
    pub fn parent_name(&self) -> String {
        self.home_dir
            .parent()
            .unwrap()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string()
    }
    pub fn size_label(&self) -> String {
        file_size_label(self.size)
    }
    pub fn name(&self) -> String {
        self.home_dir
            .file_name()
            .unwrap()
            .to_string_lossy()
            .to_string()
    }
    // pub fn cache_len(&self) -> usize {
    //     self.cache_folders.len()
    // }
}
