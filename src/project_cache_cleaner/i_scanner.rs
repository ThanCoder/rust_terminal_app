use std::collections::HashSet;

use crate::project_cache_cleaner::project_type::ProjectType;

// pub trait IScanner {}

pub trait IProjectCacheScanner {
    fn project_type(&self) -> ProjectType;
    fn cache_folder_names(&self) -> HashSet<String>;
    fn is_match(&self, filename: &str) -> bool;
    fn should_queue_sub_folder(&self, dirname: &str) -> bool;
}

pub trait ISystemCacheScanner {
    fn project_type(&self) -> &'static str;
    fn is_match(&self, dirname: &str) -> bool;
}
