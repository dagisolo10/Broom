use std::{fs::*, path::PathBuf};

#[derive(Debug)]
pub struct Directory {
    pub size: u64,
    pub path: PathBuf,
}

pub const ARTIFACTS: &[&str] = &["target", "node_modules"];

pub fn help() {
    println!(
        "
Broom - Find and clean build artifacts

USAGE:
    broom [PATH] [OPTIONS]

ARGUMENTS:
    [PATH]              Directory to scan (defaults to current directory)

OPTIONS:
    -s <DIRS>           Skip directories, separated by '|'
    -h, --help          Display this help message

EXAMPLES:
    broom                                           Scan current working directory
    broom ~/Projects                                Scan ~/Projects
    broom ~/Projects -s \"project-1|project-2\"       Skip specified directories
    broom --help                                    Display this help message

SUPPORTED ARTIFACTS:
    target              Rust build artifacts
    node_modules        JavaScript/TypeScript dependencies
"
    );
}

pub fn to_label(bytes: u64) -> (&'static str, f64) {
    match bytes {
        0..=999 => ("B", bytes as f64),
        1_000..=999_999 => ("KB", bytes as f64 / 1_000.0),
        1_000_000..=999_999_999 => ("MB", bytes as f64 / 1_000_000.0),
        1_000_000_000..=999_999_999_999 => ("GB", bytes as f64 / 1_000_000_000.0),
        _ => ("TB", bytes as f64 / 1_000_000_000_000.0),
    }
}

fn dir_size(path: &PathBuf) -> Result<u64, std::io::Error> {
    let mut total = 0;

    let directory = read_dir(path)?;

    for entry in directory {
        let Ok(entry) = entry else {
            continue;
        };

        total += entry_size(&entry)?;
    }

    Ok(total)
}

fn entry_size(entry: &DirEntry) -> Result<u64, std::io::Error> {
    let file_type = entry.file_type()?;

    if file_type.is_dir() {
        dir_size(&entry.path())
    } else {
        Ok(entry.metadata()?.len())
    }
}

pub fn walk(path: PathBuf, skipped_dirs: &Vec<String>) -> Result<Vec<Directory>, std::io::Error> {
    let mut artifacts: Vec<Directory> = vec![];

    let directory = read_dir(path)?;

    for entry in directory {
        let Ok(entry) = entry else {
            continue;
        };

        let Ok(file_type) = entry.file_type() else {
            continue;
        };

        if !file_type.is_dir() {
            continue;
        }

        let path = entry.path();

        let file_name = entry.file_name().to_string_lossy().to_string();
        let is_art = ARTIFACTS.contains(&file_name.as_str());

        if skipped_dirs.contains(&file_name) {
            continue;
        }

        if is_art {
            let Ok(size) = dir_size(&path) else {
                continue;
            };

            artifacts.push(Directory { size, path });
        } else {
            let arts = walk(path, skipped_dirs)?;
            artifacts.extend(arts);
        }
    }

    artifacts.sort_by_key(|dir| std::cmp::Reverse(dir.size));

    Ok(artifacts)
}
