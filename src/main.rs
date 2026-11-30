use std::{
    env,
    fs::{DirEntry, read_dir, remove_dir},
    path::PathBuf,
};

#[derive(Debug)]
struct Directory {
    size: u64,
    path: PathBuf,
}

const ARTIFACTS: &[&str] = &["target", "node_modules"];

fn main() -> Result<(), String> {
    let mut args = env::args();

    args.next(); // skip the path

    let path: PathBuf = match args.next() {
        Some(arg) => PathBuf::from(arg),
        None => {
            let Ok(home) = env::current_dir() else {
                return Err(format!(
                    "Invalid current directory. Please choose a valid directory"
                ));
            };
            home
        }
    };

    let confirmed = match args.next() {
        None => false,
        Some(arg) => arg.as_str() == "d",
    };

    println!("PATH {:?}\n", &path);

    let artifacts = walk(path).map_err(|err| err.to_string())?;

    let mut deleted: Vec<Directory> = vec![];

    for art in artifacts {
        // let (label, size) = to_label(art.size);
        // println!("{:?}: {:?}", art.path, format!("{:.2} {}", size, label));

        if confirmed {
            match remove_dir(&art.path) {
                Err(_) => continue,
                Ok(_) => deleted.push(art),
            }
        }
    }

    let (label, total_size) = to_label(deleted.iter().map(|dir| dir.size).sum());

    println!("Deleted {} folders and {total_size} {label}", deleted.len());

    Ok(())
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

fn walk(path: PathBuf) -> Result<Vec<Directory>, std::io::Error> {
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

        if is_art {
            let Ok(size) = dir_size(&entry.path()) else {
                continue;
            };

            artifacts.push(Directory {
                size,
                path: entry.path(),
            });
        }

        if file_type.is_dir() && !is_art {
            let arts = walk(path).map_err(|err| err)?;
            artifacts.extend(arts);
        }
    }

    artifacts.sort_by_key(|dir| std::cmp::Reverse(dir.size));

    Ok(artifacts)
}
