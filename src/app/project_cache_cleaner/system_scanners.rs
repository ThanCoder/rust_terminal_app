use crate::app::project_cache_cleaner::i_scanner::ISystemCacheScanner;

pub struct GoCacheScanner;

impl ISystemCacheScanner for GoCacheScanner {
    fn is_match(&self, dirname: &str) -> bool {
        dirname == ".go_cache"
    }

    fn project_type(&self) -> &'static str {
        "Go Cache"
    }
}

pub struct DartPubCacheScanner;

impl ISystemCacheScanner for DartPubCacheScanner {
    fn is_match(&self, dirname: &str) -> bool {
        dirname == ".pub-cache"
    }

    fn project_type(&self) -> &'static str {
        "Dart Pub Cache"
    }
}

pub struct DartServerCacheScanner;

impl ISystemCacheScanner for DartServerCacheScanner {
    fn is_match(&self, dirname: &str) -> bool {
        dirname == ".dartServer"
    }

    fn project_type(&self) -> &'static str {
        "Dart Server Cache"
    }
}

// pub struct GradleCacheScanner;

// impl ISystemCacheScanner for GradleCacheScanner {
//     fn is_match(&self, dirname: &str) -> bool {
//         dirname == ".gradle"
//     }
//     fn cache_folder_names(&self) -> std::collections::HashSet<String> {
//         HashSet::from(["caches".to_string()])
//     }

//     fn project_type(&self) -> &'static str {
//         "Gradle Cache"
//     }
// }

pub struct LinuxCacheScanner;

impl ISystemCacheScanner for LinuxCacheScanner {
    fn is_match(&self, dirname: &str) -> bool {
        dirname == ".cache"
    }

    fn project_type(&self) -> &'static str {
        "Linux Cache"
    }
}
