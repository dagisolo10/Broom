use std::{
    env,
    fs::{DirEntry, read_dir},
    path::PathBuf,
};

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

    println!("PATH {:?}\n", &path);

    let arts = walk(path);
    let arts: Vec<PathBuf> = arts.iter().map(|art| art.path()).collect();

    println!("ARTIFACTS: {arts:#?}");

    Ok(())
}

fn walk(path: PathBuf) -> Vec<DirEntry> {
    let mut artifacts: Vec<DirEntry> = vec![];

    let Ok(directory) = read_dir(path) else {
        return artifacts;
    };

    let entries: Vec<DirEntry> = directory
        .filter_map(|entry| match entry {
            Err(_) => None,
            Ok(entry) => Some(entry),
        })
        .collect();

    for entry in entries {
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
            artifacts.push(entry);
        }

        if file_type.is_dir() && !is_art {
            artifacts.extend(walk(path));
        }
    }

    artifacts
}
