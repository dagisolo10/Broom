use broom::*;
use dialoguer::{Confirm, MultiSelect};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args();

    args.next(); // Skip executable name

    let first_arg = args.next();

    if matches!(first_arg.as_deref(), Some("-h" | "--help")) {
        help();
        return Ok(());
    }

    let path = match first_arg {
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
