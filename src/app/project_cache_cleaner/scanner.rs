use std::{collections::HashSet, path::PathBuf};

use terminal_app_rs::utils::folder_size;

use crate::app::project_cache_cleaner::{
    i_scanner::{IProjectCacheScanner, ISystemCacheScanner},
    project_info::ProjectInfo,
    project_scanners::*,
    system_scanners::*,
};
#[derive(Debug)]
pub enum CacheScanType {
    All,
    Project,
    System,
}

pub struct ProjectScanner {
    pub projects_caches: Vec<ProjectInfo>,
    pub system_caches: Vec<ProjectInfo>,
    pub project_scanners: Vec<Box<dyn IProjectCacheScanner>>,
    pub system_scanners: Vec<Box<dyn ISystemCacheScanner>>,
    use_thread: bool,
}

impl ProjectScanner {
    pub fn new() -> ProjectScanner {
        ProjectScanner {
            use_thread: false,
            system_caches: vec![],
            projects_caches: vec![],
            system_scanners: vec![
                Box::new(GoCacheScanner),
                Box::new(DartPubCacheScanner),
                Box::new(DartServerCacheScanner),
                Box::new(LinuxCacheScanner),
                // Box::new(GradleCacheScanner),
            ],
            project_scanners: vec![
                Box::new(FlutterScanner),
                Box::new(RustScanner),
                Box::new(NodejsScanner),
                Box::new(GoScanner),
                Box::new(PythonScanner),
                Box::new(ZigScanner),
                Box::new(CppVcpkgScanner),
                Box::new(CppVcpkgScanner),
                Box::new(CppCmakeScanner),
                Box::new(DotnetScanner),
            ],
        }
    }
    pub fn set_use_thread(&mut self, use_thread: bool) -> &mut Self {
        self.use_thread = use_thread;
        self
    }

    pub fn scan(
        &mut self,
        root_home: PathBuf,
        project_home: PathBuf,
        cache_scan_type: CacheScanType,
    ) {
        self.projects_caches.clear();
        self.system_caches.clear();

        match cache_scan_type {
            CacheScanType::All => {
                self.scan_system_cache(root_home);
                self.scan_project_cache(project_home);
            }
            CacheScanType::Project => {
                self.scan_project_cache(project_home);
            }
            CacheScanType::System => {
                self.scan_system_cache(root_home);
            }
        }
    }
    // system scanner
    fn scan_system_cache(&mut self, root_home: PathBuf) {
        if self.system_scanners.is_empty() {
            return;
        }
        let Ok(entires) = root_home.read_dir() else {
            return;
        };
        for entry in entires.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();

            for scanner in self.system_scanners.iter() {
                if !scanner.is_match(name.as_str()) {
                    continue;
                }
                let size = folder_size(&entry.path(), self.use_thread);

                self.system_caches.push(ProjectInfo {
                    p_type: scanner.project_type(),
                    home_dir: entry.path(),
                    cache_folders: vec![entry.path()],
                    size: size,
                });
            }
        }
    }

    fn scan_project_cache(&mut self, project_home: PathBuf) {
        if self.project_scanners.is_empty() {
            return;
        }

        let mut sub_folders = vec![project_home];

        while let Some(dir) = sub_folders.pop() {
            let Ok(entries) = dir.read_dir() else {
                continue;
            };

            let mut caches: HashSet<PathBuf> = HashSet::new();
            let mut match_scanner = None;
            let mut child_folders = Vec::new();

            let entries: Vec<_> = entries.flatten().collect();

            // 1. အရင်ဆုံး Project ကို ရှာမယ်။
            for entry in &entries {
                let path = entry.path();

                if !path.is_file() {
                    continue;
                }

                let Some(name) = path.file_name().and_then(|e| e.to_str()) else {
                    continue;
                };

                for scanner in &self.project_scanners {
                    if scanner.is_match(name) {
                        match_scanner = Some(scanner);
                        break;
                    }
                }

                if match_scanner.is_some() {
                    break;
                }
            }

            // 2. Project ကို သိပြီးမှ Folder တွေကို စစ်မယ်။
            for entry in entries {
                let path = entry.path();

                if !path.is_dir() {
                    continue;
                }

                let Some(name) = path.file_name().and_then(|e| e.to_str()) else {
                    continue;
                };

                let mut is_cache = false;

                for scanner in &self.project_scanners {
                    if scanner.cache_folder_names().contains(name) {
                        caches.insert(path.clone());
                        is_cache = true;
                    }
                }

                if is_cache {
                    continue;
                }

                // Project မတွေ့သေးရင် အားလုံးကို ဆက်ရှာနိုင်ရမယ်။
                let should_queue = match match_scanner {
                    Some(scanner) => scanner.should_queue_sub_folder(name),
                    None => true,
                };

                if should_queue {
                    child_folders.push(path);
                }
            }

            if let Some(scanner) = match_scanner {
                let size: u64 = caches.iter().map(|p| folder_size(p, self.use_thread)).sum();
                // let size: u64 = caches.par_iter().map(|p| folder_size(p)).sum();

                if size > 5 * 1024 * 1024 {
                    self.projects_caches.push(ProjectInfo {
                        p_type: scanner.project_type(),
                        home_dir: dir.clone(),
                        cache_folders: caches.into_iter().collect(),
                        size,
                    });
                }
            }

            sub_folders.extend(child_folders);
        }
    }
}
