use std::collections::HashSet;

use crate::project_cache_cleaner::{i_scanner::IProjectCacheScanner, project_type::ProjectType};

pub struct FlutterScanner;
impl IProjectCacheScanner for FlutterScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::Flutter
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "pubspec.yaml"
    }

    fn should_queue_sub_folder(&self, dirname: &str) -> bool {
        if dirname == "example" {
            return true;
        }
        false
    }

    fn cache_folder_names(&self) -> std::collections::HashSet<String> {
        HashSet::from([".dart_tool".to_string(), "build".to_string()])
    }
}

pub struct RustScanner;

impl IProjectCacheScanner for RustScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::Rust
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from(["target".to_owned()])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "Cargo.toml"
    }
}

pub struct NodejsScanner;

impl IProjectCacheScanner for NodejsScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::Nodejs
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from(["node_modules".to_owned()])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "package.json"
    }
}

pub struct GoScanner;

impl IProjectCacheScanner for GoScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::Go
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from(["build".to_owned(), "bin".to_owned()])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "go.mod"
    }
}

pub struct PythonScanner;
impl IProjectCacheScanner for PythonScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::Python
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from([
            "__pycache__".to_owned(),
            ".venv".to_owned(),
            "venv".to_owned(),
            ".pytest_cache".to_owned(),
        ])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "requirements.txt" || filename == "pyproject.toml"
    }
}

pub struct ZigScanner;

impl IProjectCacheScanner for ZigScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::Zig
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from([".zig-cache".to_owned(), "ig-out".to_owned()])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "build.zig"
    }
}

pub struct CppVcpkgScanner;

impl IProjectCacheScanner for CppVcpkgScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::CppVcpkg
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from(["out".to_owned(), "build".to_owned()])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "vcpkg.json"
    }
}

pub struct CppCmakeScanner;

impl IProjectCacheScanner for CppCmakeScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::CppCmake
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from(["build".to_owned()])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == "CMakeLists.txt"
    }
}

pub struct DotnetScanner;

impl IProjectCacheScanner for DotnetScanner {
    fn project_type(&self) -> super::project_type::ProjectType {
        ProjectType::Dotnet
    }

    fn should_queue_sub_folder(&self, _: &str) -> bool {
        return false;
    }

    fn cache_folder_names(&self) -> HashSet<String> {
        HashSet::from(["obj".to_owned(), "bin".to_owned()])
    }

    fn is_match(&self, filename: &str) -> bool {
        filename == ".csproj"
    }
}
