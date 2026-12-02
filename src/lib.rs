// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS asp - Arch build server/abs tooling wrapper.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AspError {
    EmptyPackage,
    EmptyUrl,
    PackageNotFound(String),
}

impl fmt::Display for AspError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPackage => write!(f, "package name must not be empty"),
            Self::EmptyUrl => write!(f, "URL must not be empty"),
            Self::PackageNotFound(p) => write!(f, "package not found: {p}"),
        }
    }
}

impl std::error::Error for AspError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Repo {
    Core,
    Extra,
    Community,
    Multilib,
    Testing,
    CommunityTesting,
    MultilibTesting,
}

impl Repo {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Core => "core",
            Self::Extra => "extra",
            Self::Community => "community",
            Self::Multilib => "multilib",
            Self::Testing => "testing",
            Self::CommunityTesting => "community-testing",
            Self::MultilibTesting => "multilib-testing",
        }
    }
}

impl std::str::FromStr for Repo {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "core" => Ok(Self::Core),
            "extra" => Ok(Self::Extra),
            "community" => Ok(Self::Community),
            "multilib" => Ok(Self::Multilib),
            "testing" => Ok(Self::Testing),
            "community-testing" => Ok(Self::CommunityTesting),
            "multilib-testing" => Ok(Self::MultilibTesting),
            _ => Err(format!("invalid repo: {s}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildEntry {
    pub package: String,
    pub repo: Repo,
    pub version: String,
    pub url: String,
    pub build_dir: String,
}

impl BuildEntry {
    pub fn new(
        package: impl Into<String>,
        repo: Repo,
        version: impl Into<String>,
        url: impl Into<String>,
    ) -> Result<Self, AspError> {
        let package = package.into();
        let url = url.into();
        if package.is_empty() {
            return Err(AspError::EmptyPackage);
        }
        if url.is_empty() {
            return Err(AspError::EmptyUrl);
        }
        let build_dir = format!("/var/lib/asp/builds/{}", package);
        Ok(Self {
            package,
            repo,
            version: version.into(),
            url,
            build_dir,
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AspState {
    pub builds: BTreeMap<String, BuildEntry>,
    pub active_builds: Vec<String>,
    pub queue: Vec<String>,
}

impl AspState {
    pub fn new() -> Self {
        Self {
            builds: BTreeMap::new(),
            active_builds: vec![],
            queue: vec![],
        }
    }

    pub fn add_build(&mut self, entry: BuildEntry) -> Result<(), AspError> {
        self.builds.insert(entry.package.clone(), entry);
        Ok(())
    }

    pub fn remove_build(&mut self, package: &str) -> Result<BuildEntry, AspError> {
        self.builds
            .remove(package)
            .ok_or_else(|| AspError::PackageNotFound(package.to_string()))
    }

    pub fn get_build(&self, package: &str) -> Option<&BuildEntry> {
        self.builds.get(package)
    }

    pub fn set_active(&mut self, package: &str) -> Result<(), AspError> {
        if !self.builds.contains_key(package) {
            return Err(AspError::PackageNotFound(package.to_string()));
        }
        if !self.active_builds.contains(&package.to_string()) {
            self.active_builds.push(package.to_string());
        }
        Ok(())
    }

    pub fn clear_active(&mut self, package: &str) {
        self.active_builds.retain(|p| p != package);
    }

    pub fn enqueue(&mut self, package: &str) {
        if !self.queue.contains(&package.to_string()) {
            self.queue.push(package.to_string());
        }
    }

    pub fn dequeue(&mut self) -> Option<String> {
        self.queue.pop()
    }

    pub fn list_builds(&self) -> Vec<&BuildEntry> {
        self.builds.values().collect()
    }

    pub fn list_by_repo(&self, repo: Repo) -> Vec<&BuildEntry> {
        self.builds.values().filter(|b| b.repo == repo).collect()
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_ASP_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/asp.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        // Atomic write via sibling temp file + rename; owner-only mode —
        // ASP state must not be world-writable state.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let json = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&json).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for AspState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_state() {
        let state = AspState::new();
        assert_eq!(state.builds.len(), 0);
    }

    #[test]
    fn test_add_build() {
        let mut state = AspState::new();
        let entry =
            BuildEntry::new("test-pkg", Repo::Core, "1.0.0", "https://git.example.com").unwrap();
        state.add_build(entry).unwrap();
        assert_eq!(state.builds.len(), 1);
    }

    #[test]
    fn test_empty_package_rejected() {
        let entry = BuildEntry::new("", Repo::Core, "1.0.0", "https://git.example.com");
        assert!(entry.is_err());
    }

    #[test]
    fn test_empty_url_rejected() {
        let entry = BuildEntry::new("test-pkg", Repo::Core, "1.0.0", "");
        assert!(entry.is_err());
    }

    #[test]
    fn test_set_active() {
        let mut state = AspState::new();
        let entry =
            BuildEntry::new("test-pkg", Repo::Core, "1.0.0", "https://git.example.com").unwrap();
        state.add_build(entry).unwrap();
        state.set_active("test-pkg").unwrap();
        assert_eq!(state.active_builds.len(), 1);
    }

    #[test]
    fn test_enqueue() {
        let mut state = AspState::new();
        state.enqueue("test-pkg");
        assert_eq!(state.queue.len(), 1);
    }

    #[test]
    fn test_list_by_repo() {
        let mut state = AspState::new();
        let entry =
            BuildEntry::new("test-pkg", Repo::Core, "1.0.0", "https://git.example.com").unwrap();
        state.add_build(entry).unwrap();
        let core_builds = state.list_by_repo(Repo::Core);
        assert_eq!(core_builds.len(), 1);
    }

    #[test]
    fn test_persistence() {
        let mut state = AspState::new();
        let entry =
            BuildEntry::new("test-pkg", Repo::Core, "1.0.0", "https://git.example.com").unwrap();
        state.add_build(entry).unwrap();
        let path = PathBuf::from("/tmp/test-asp.json");
        state.save_to(&path).unwrap();
        let state2 = AspState::load_from(&path).unwrap();
        assert_eq!(state2.builds.len(), 1);
        std::fs::remove_file(path).ok();
    }
}
