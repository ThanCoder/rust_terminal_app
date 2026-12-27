use std::{fs::read_dir, path::PathBuf};

use terminal_rc::utils::folder_size;

use crate::project_cache_cleaner::{
    i_scanner::IScanner,
    project_info::ProjectInfo,
    scanners::{FlutterScanner, RustScanner},
};

pub struct ProjectScanner {
    pub projects: Vec<ProjectInfo>,
    scanners: Vec<Box<dyn IScanner>>,
}

impl ProjectScanner {
    pub fn new() -> ProjectScanner {
        ProjectScanner {
            projects: vec![],
            scanners: vec![Box::new(FlutterScanner), Box::new(RustScanner)],
        }
    }

    pub fn scan(&mut self, home_dir: PathBuf) {
        // scanner မရှိရင် ပေးမသွားဘူး
        if self.scanners.is_empty() {
            return;
        }
        self.projects.clear();
        let mut sub_folders: Vec<PathBuf> = vec![];
        sub_folders.push(home_dir);

        while !sub_folders.is_empty() {
            let dir = sub_folders.pop().unwrap();

            if dir.is_dir() {
                for e in read_dir(dir).unwrap() {
                    let p = e.unwrap().path();

                    if p.is_file() {
                        // check file
                        let name = p.file_name().unwrap();
                        for scanner in &self.scanners {
                            if scanner.is_match(&name.to_string_lossy().to_string()) {
                                let p = scanner.process(p.parent().unwrap().to_path_buf());
                                match p {
                                    None => {}
                                    Some(val) => {
                                        if !exists_info(&self.projects, &val) {
                                            let mut pro = val;
                                            pro.size = folder_size(&pro.home_dir);
                                            self.projects.push(pro);
                                        }
                                    }
                                }
                                continue;
                            }
                        }
                        // println!("path: {:?}", name);
                    } else if p.is_dir() {
                        sub_folders.push(p);
                    }
                }
            }
        }
    }
}

fn exists_info(list: &Vec<ProjectInfo>, info: &ProjectInfo) -> bool {
    for e in list {
        // println!("{:#?} = {:#?}", e.home_dir, info.home_dir);

        if e.home_dir.eq(&info.home_dir) {
            return true;
        }
    }
    false
}
