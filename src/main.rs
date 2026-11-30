use std::{
    env,
    fs::{self, DirEntry, read_dir},
    path::PathBuf,
};

use dialoguer::{Confirm, MultiSelect};

#[derive(Debug)]
struct Directory {
    size: u64,
    path: PathBuf,
}

const ARTIFACTS: &[&str] = &["target", "node_modules"];

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args();

    args.next(); // Skip executable name

    let first_arg = args.next();

    if matches!(first_arg.as_deref(), Some("-h" | "--help")) {
        help();
        return Ok(());
    }

    let path = match args.next() {
        Some(arg) => PathBuf::from(arg),
        None => env::current_dir()?,
    };

    let skipped_dirs: Vec<String> = match args.next().as_deref() {
        Some("-s") => args
            .next()
            .unwrap_or_default()
            .split('|')
            .map(String::from)
            .collect(),
        _ => Vec::new(),
    };

    println!("Skipped directories: {:?}", &skipped_dirs);

    println!("Scanning: {}\n", path.display());

    let artifacts = walk(path, &skipped_dirs)?;

    if artifacts.is_empty() {
        println!("No artifacts found.");
        return Ok(());
    }

    let total_artifacts = artifacts.len();
    let total_size: u64 = artifacts.iter().map(|art| art.size).sum();
    let (label, size) = to_label(total_size);

    println!("Found {total_artifacts} artifacts.");
    println!("Total storage: {size:.2} {label}");
    println!();

    let items: Vec<String> = artifacts
        .iter()
        .map(|art| {
            let (label, size) = to_label(art.size);
            format!("{size:.2} {label}  {}", art.path.display())
        })
        .collect();

    let selected = MultiSelect::new()
        .with_prompt("Select artifacts to delete")
        .items(&items)
        .report(false)
        .interact()?;

    if selected.is_empty() {
        println!("No artifacts selected.");
        return Ok(());
    }

    println!("\nSelected artifacts:\n");

    let selected_size: u64 = selected
        .iter()
        .map(|&index| {
            let art = &artifacts[index];
            let (label, size) = to_label(art.size);

            println!(
                "  {:>2}. {} ({:.2} {})",
                index + 1,
                art.path.display(),
                size,
                label
            );

            art.size
        })
        .sum();

    let (label, size) = to_label(selected_size);

    println!(
        "\nSelected: {} folders ({:.2} {})",
        selected.len(),
        size,
        label
    );

    let confirmed = Confirm::new()
        .with_prompt("Are you sure you want to delete these artifacts?")
        .default(false)
        .interact()?;

    if !confirmed {
        println!("Deletion cancelled.");
        return Ok(());
    }

    let mut deleted = Vec::new();

    for index in selected {
        let art = &artifacts[index];

        match fs::remove_dir_all(&art.path) {
            Ok(_) => deleted.push(art),
            Err(err) => {
                eprintln!("Failed to delete {}: {}", art.path.display(), err);
            }
        }
    }

    let deleted_size: u64 = deleted.iter().map(|dir| dir.size).sum();
    let (label, size) = to_label(deleted_size);

    println!(
        "\nDeleted {} folders and {:.2} {}",
        deleted.len(),
        size,
        label
    );

    Ok(())
}

fn help() {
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

fn to_label(bytes: u64) -> (&'static str, f64) {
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

fn walk(path: PathBuf, skipped_dirs: &Vec<String>) -> Result<Vec<Directory>, std::io::Error> {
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
