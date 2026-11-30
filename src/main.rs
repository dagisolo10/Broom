use std::{env, fs, path::PathBuf};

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

    println!("path {:?}", &path);

    let directory = fs::read_dir(path).map_err(|err| format!("{err}"))?;

    let entries: Vec<String> = directory
        .filter_map(|entry| match entry {
            Err(_) => None,
            Ok(entry) => Some(entry.file_name().to_string_lossy().to_string()),
        })
        .collect();

    for file_name in entries {
        println!("{:?}", file_name);
    }

    Ok(())
}
