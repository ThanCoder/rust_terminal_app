use std::{collections::HashSet, path::PathBuf};

use rayon::iter::ParallelIterator;
use terminal_rc::utils::folder_size;

use crate::project_cache_cleaner::{
    i_scanner::{IProjectCacheScanner, ISystemCacheScanner},
    info_table::show_info_table,
    project_cache_clean_utils::show_project_clean_option,
    project_info::ProjectInfo,
    project_scanners::{
        CppCmakeScanner, CppVcpkgScanner, DotnetScanner, FlutterScanner, GoScanner, NodejsScanner,
        PythonScanner, RustScanner, ZigScanner,
    },
    system_scanners::{DartPubCacheScanner, DartServerCacheScanner, GoCacheScanner},
};

pub struct ProjectScanner {
    pub projects: Vec<ProjectInfo>,
    pub project_scanners: Vec<Box<dyn IProjectCacheScanner>>,
    pub system_scanners: Vec<Box<dyn ISystemCacheScanner>>,
}

impl ProjectScanner {
    pub fn new() -> ProjectScanner {
        ProjectScanner {
            projects: vec![],
            system_scanners: vec![
                Box::new(GoCacheScanner),
                Box::new(DartPubCacheScanner),
                Box::new(DartServerCacheScanner),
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

    pub fn scan_system_cache(&mut self, root_home: PathBuf) {
        if self.system_scanners.is_empty() {
            return;
        }
    }

    pub fn scan_project_cache(&mut self, home_dir: PathBuf) {
        if self.project_scanners.is_empty() {
            return;
        }

        let mut sub_folders = vec![home_dir];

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
                let size: u64 = caches.iter().map(|p| folder_size(p)).sum();
                // let size: u64 = caches.par_iter().map(|p| folder_size(p)).sum();

                if size > 5 * 1024 * 1024 {
                    self.projects.push(ProjectInfo {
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

    pub fn show_info_table(&mut self, home_dir: PathBuf, project_home: PathBuf) {
        self.projects.clear();

        // show table
        show_info_table(self, home_dir, project_home);

        if self.projects.is_empty() {
            return;
        }
        // clean
        show_project_clean_option(self);
    }
}
