use std::path::PathBuf;

use crate::project_cache_cleaner::{project_info::ProjectInfo, project_type::ProjectType};

pub trait IScanner: Send + Sync {
    fn project_type(&self) -> ProjectType;
    fn cache_folder_names(&self) -> Vec<String>;
    fn is_match(&self, filename: &String) -> bool;
    fn should_queue_sub_folder(&self, _dirname: &str) -> bool {
        return false;
    }
    fn process(&self, current_dir: PathBuf) -> Option<ProjectInfo> {
        let cache_names = self.cache_folder_names();

        let mut cache_folders = Vec::new();
        let mut subs = vec![current_dir.clone()];

        while let Some(dir) = subs.pop() {
            let Ok(entries) = dir.read_dir() else {
                continue;
            };

            for entry in entries {
                let Ok(entry) = entry else {
                    continue;
                };

                let path = entry.path();

                if !path.is_dir() {
                    continue;
                }

                let dirname = entry.file_name().to_string_lossy().into_owned();

                // Cache folder found
                if cache_names.contains(&dirname) {
                    cache_folders.push(path);
                    continue;
                }

                // Queue sub folder
                if self.should_queue_sub_folder(&dirname) {
                    subs.push(path);
                }
            }
        }

        if cache_folders.is_empty() {
            return None;
        }

        Some(ProjectInfo {
            home_dir: current_dir,
            p_type: self.project_type(),
            cache_folders,
            size: 0,
        })
    }
}
