//! General purpose INI parser for Cuii3D.
//! Supports sections, comments, and recursive includes.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

pub type IniData = HashMap<String, HashMap<String, String>>;

pub struct IniParser;

impl IniParser {
    /// Loads an INI file and its recursive includes.
    pub fn load_recursive(path: &Path) -> IniData {
        let mut visited = HashSet::new();
        Self::load_internal(path, &mut visited)
    }

    fn load_internal(path: &Path, visited: &mut HashSet<PathBuf>) -> IniData {
        let mut sections = HashMap::new();

        let absolute_path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if visited.contains(&absolute_path) {
            return sections;
        }
        visited.insert(absolute_path.clone());

        if !path.exists() {
            return sections;
        }

        let contents = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return sections,
        };

        let base_dir = path.parent().unwrap_or_else(|| std::path::Path::new(""));
        let mut current_section = String::new();

        for line in contents.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with("[!INCLUDE") {
                if let Some(include_path) = Self::parse_include_path(line) {
                    let mut full_include_path = PathBuf::from(base_dir);
                    full_include_path.push(include_path);
                    let included_sections = Self::load_internal(&full_include_path, visited);
                    for (sec, vals) in included_sections {
                        sections
                            .entry(sec)
                            .or_insert_with(HashMap::new)
                            .extend(vals);
                    }
                }
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].to_lowercase();
                continue;
            }
            if let Some(eq_pos) = line.find('=') {
                let key = line[..eq_pos].trim().to_lowercase();
                let value = line[eq_pos + 1..].trim().to_string();
                sections
                    .entry(current_section.clone())
                    .or_insert_with(HashMap::new)
                    .insert(key, value);
            }
        }

        sections
    }

    fn parse_include_path(line: &str) -> Option<String> {
        // Expected format: [!INCLUDE type "path"]
        let content = &line[9..line.len() - 1]; // remove [!INCLUDE and ]
        let parts: Vec<&str> = content.splitn(2, ' ').collect();
        if parts.len() < 2 {
            return None;
        }
        let path = parts[1].trim();
        if path.starts_with('"') && path.ends_with('"') {
            Some(path[1..path.len() - 1].to_string())
        } else {
            Some(path.to_string())
        }
    }
}
