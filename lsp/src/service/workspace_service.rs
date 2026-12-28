/*
 * This file is part of discord-presence. Extension for Zed that adds support for Discord Rich Presence using LSP.
 *
 * Copyright (c) 2024 Steinhübl
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <http://www.gnu.org/licenses/>
 */

use crate::error::{PresenceError, Result};
use std::ffi::OsStr;
use std::path::Path;

#[derive(Debug)]
pub struct WorkspaceService {
    name: String,
    path: Option<String>,
}

impl WorkspaceService {
    pub fn new() -> Self {
        Self {
            name: String::new(),
            path: None,
        }
    }

    pub fn set_workspace(&mut self, workspace_path: &Path) -> Result<()> {
        let path = workspace_path
            .to_str()
            .ok_or_else(|| PresenceError::Config("Invalid workspace path encoding".to_string()))?;

        let name = workspace_path
            .file_name()
            .and_then(OsStr::to_str)
            .unwrap_or_else(|| root_name(path));

        self.name = name.to_string();
        self.path = Some(path.to_string());

        Ok(())
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }
}

/// Names a workspace that is a root and so has no file name: `repo` for the
/// network share `\\server\repo`, `C:` for `C:\`, and `/` for `/`.
fn root_name(path: &str) -> &str {
    path.split(['/', '\\'])
        .rfind(|part| !part.is_empty())
        .unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace_name(path: &str) -> String {
        let mut workspace = WorkspaceService::new();
        workspace.set_workspace(Path::new(path)).unwrap();
        assert_eq!(workspace.path(), Some(path));
        workspace.name().to_string()
    }

    #[test]
    fn test_set_workspace_uses_directory_name() {
        assert_eq!(workspace_name("/home/user/project"), "project");
    }

    #[test]
    fn test_set_workspace_accepts_filesystem_root() {
        assert_eq!(workspace_name("/"), "/");
    }

    #[cfg(windows)]
    #[test]
    fn test_set_workspace_accepts_windows_roots() {
        assert_eq!(workspace_name(r"\\192.168.0.199\repo"), "repo");
        assert_eq!(workspace_name(r"\\192.168.0.199\repo\"), "repo");
        assert_eq!(workspace_name(r"\\192.168.0.199\repo\project"), "project");
        assert_eq!(workspace_name(r"C:\"), "C:");
    }

    #[test]
    fn test_root_name() {
        assert_eq!(root_name(r"\\192.168.0.199\repo"), "repo");
        assert_eq!(root_name(r"\\192.168.0.199\repo\"), "repo");
        assert_eq!(root_name(r"C:\"), "C:");
        assert_eq!(root_name("/"), "/");
    }
}
