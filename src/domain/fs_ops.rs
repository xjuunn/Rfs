use anyhow::Result;
use std::fs;
use std::path::Path;
use walkdir::{DirEntry, WalkDir};

use glob::Pattern;

pub fn list_dir(path: &str) -> Result<()> {
    let entries = fs::read_dir(path)?;
    for entry in entries {
        let entry = entry?;
        println!("{}", entry.file_name().to_string_lossy());
    }
    Ok(())
}

pub fn remove(path: &str, recursive: bool) -> Result<()> {
    let metadata = fs::metadata(path)?;
    if metadata.is_dir() {
        if recursive {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    } else {
        fs::remove_file(path)?;
    }
    println!("removed: {}", path);
    Ok(())
}

pub fn tree_dir(path: &str, max_depth: Option<usize>) -> Result<()> {
    let path = Path::new(path);
    println!("{}", path.display());
    visit_dir(path, "", 0, max_depth)?;
    Ok(())
}

fn visit_dir(path: &Path, prefix: &str, depth: usize, max_depth: Option<usize>) -> Result<()> {
    if let Some(max) = max_depth {
        if depth > max {
            return Ok(());
        }
    }

    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };

    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    let len = entries.len();
    for (i, entry) in entries.into_iter().enumerate() {
        let is_last_entry = i == len - 1;
        let file_name = entry.file_name().to_string_lossy().to_string();
        let connector = if is_last_entry {
            "└──"
        } else {
            "├──"
        };
        println!("{}{} {}", prefix, connector, file_name);
        let path = entry.path();
        if path.is_dir() {
            let new_prefix = if is_last_entry {
                format!("{}    ", prefix)
            } else {
                format!("{}│   ", prefix)
            };
            visit_dir(&path, &new_prefix, depth + 1, max_depth)?;
        }
    }
    Ok(())
}

fn parse_conditions(conditions: Vec<String>) -> Vec<Box<dyn Filter>> {
    let mut filters: Vec<Box<dyn Filter>> = Vec::new();
    for cond in conditions {
        if cond.starts_with("size") {
            if let Some(filter) = parse_size_condition(&cond) {
                filters.push(Box::new(filter));
                continue;
            }
        }
        if let Some((key, value)) = cond.split_once("=") {
            match key {
                "name" => {
                    if let Ok(pattern) = Pattern::new(value) {
                        filters.push(Box::new(NameFilter { pattern }));
                    }
                }
                "type" => filters.push(Box::new(TypeFilter {
                    file_type: value.to_string(),
                })),
                _ => {}
            }
        }
    }
    filters
}

pub fn find(path: &str, conditions: Vec<String>) -> Result<()> {
    let filters = parse_conditions(conditions);
    for entry in WalkDir::new(path) {
        let entry = entry?;
        let path = entry.path();
        if apply_filters(&filters, &entry) {
            println!("{}", path.display());
        }
    }
    Ok(())
}

fn apply_filters(filters: &[Box<dyn Filter>], entry: &walkdir::DirEntry) -> bool {
    for filter in filters {
        if !filter.matches(entry) {
            return false;
        }
    }
    true
}

trait Filter {
    fn matches(&self, entry: &DirEntry) -> bool;
}

struct NameFilter {
    pattern: Pattern,
}

impl Filter for NameFilter {
    fn matches(&self, entry: &DirEntry) -> bool {
        let name = entry.file_name().to_string_lossy();
        self.pattern.matches(&name)
    }
}

struct TypeFilter {
    file_type: String,
}

impl Filter for TypeFilter {
    fn matches(&self, entry: &DirEntry) -> bool {
        match self.file_type.as_str() {
            "file" => entry.file_type().is_file(),
            "dir" => entry.file_type().is_dir(),
            _ => true,
        }
    }
}

enum SizeOp {
    Greater,
    Less,
}

struct SizeFilter {
    op: SizeOp,
    size: u64, // bytes
}

impl Filter for SizeFilter {
    fn matches(&self, entry: &DirEntry) -> bool {
        if !entry.file_type().is_file() {
            return false;
        }

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => return false,
        };

        let size = metadata.len();

        match self.op {
            SizeOp::Greater => size > self.size,
            SizeOp::Less => size < self.size,
        }
    }
}

fn parse_size_condition(cond: &str) -> Option<SizeFilter> {
    if let Some((_, value)) = cond.split_once(">") {
        let size = parse_size(value.trim())?;
        return Some(SizeFilter {
            op: SizeOp::Greater,
            size,
        });
    }
    if let Some((_, value)) = cond.split_once("<") {
        let size = parse_size(value.trim())?;
        return Some(SizeFilter {
            op: SizeOp::Less,
            size,
        });
    }
    None
}

fn parse_size(value: &str) -> Option<u64> {
    let value = value.trim().to_uppercase();
    if value.ends_with("KB") {
        value[..value.len() - 2]
            .parse::<u64>()
            .ok()
            .map(|v| v * 1024)
    } else if value.ends_with("MB") {
        value[..value.len() - 2]
            .parse::<u64>()
            .ok()
            .map(|v| v * 1024 * 1024)
    } else if value.ends_with("GB") {
        value[..value.len() - 2]
            .parse::<u64>()
            .ok()
            .map(|v| v * 1024 * 1024 * 1024)
    } else {
        value.parse::<u64>().ok()
    }
}
