use anyhow::Result;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

use glob::Pattern;

#[derive(Default)]
struct FindOptions {
    name: Option<Pattern>,
    file_type: Option<String>,
}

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

fn parse_conditions(conditions: Vec<String>) -> FindOptions {
    let mut opts = FindOptions::default();
    for cond in conditions {
        if let Some((key, value)) = cond.split_once('=') {
            match key {
                "name" => {
                    if let Ok(pattern) = Pattern::new(value) {
                        opts.name = Some(pattern);
                    }
                }
                "type" => {
                    opts.file_type = Some(value.to_string());
                }
                _ => {}
            }
        }
    }
    opts
}

pub fn find(path: &str, conditions: Vec<String>) -> Result<()> {
    let opts = parse_conditions(conditions);
    for entry in WalkDir::new(path) {
        let entry = entry?;
        let entry_path = entry.path();
        if apply_filters(&opts, &entry) {
            println!("{}", entry_path.display());
        }
    }
    Ok(())
}

fn apply_filters(opts: &FindOptions, entry: &walkdir::DirEntry) -> bool {
    let file_name = entry.file_name().to_string_lossy();
    if let Some(pattern) = &opts.name {
        if !pattern.matches(&file_name) {
            return false;
        }
    }
    if let Some(t) = &opts.file_type {
        match t.as_str() {
            "file" if entry.file_type().is_dir() => return false,
            "dir" if entry.file_type().is_file() => return false,
            _ => {}
        }
    }
    true
}