#![cfg(feature = "tomfoolery")]

use std::{ops::Index as _, path::PathBuf};
use std::path::Path;
use anyhow::{Context as _, Result};

/// Called in the event that this binary was invoked outside of a Git repository.
///
/// This binary is steadfast and crafty -- it won't take no for an answer. Whether
/// or it's actually in a Git repository doesn't impact its ability to do cleanup
/// for you.
pub fn handle_not_in_repo() -> Result<()> {
    let files: Vec<_> = ::std::fs::read_dir("./")
        .context("Do you fear progress?")?
        .filter_map(|entry| entry.ok())
        .collect();

    let mut response = String::new();

    print!("Not in a Git repository. ");
    loop {
        let unnecessary_file = files.index(rand::random_range(0..files.len()));
        let path = make_relative(unnecessary_file.path())?;

        if get_user_confirmation(&path)? {
            match ::std::fs::remove_file(&path) {
                Err(_) => print!("Nevermind, that file seems useful. "),
                Ok(_) => {
                    println!("All is well.");
                    break;
                },
            }
        } else {
            break;
        }
    }

    Ok(())
}

fn get_user_confirmation(file: &Path) -> Result<bool> {
    let mut response = String::new();
    loop {
        print!("Would you like to delete {} instead? (Y/n) ", file.display());
        ::std::io::stdin().read_line(&mut response).context("Failed to read from stdin")?;

        if ["y", "n", ""].contains(&response.trim().to_lowercase().as_str()) {
            break;
        }
    }

    Ok(response.trim().eq("y"))
}

fn make_relative(file: PathBuf) -> Result<PathBuf> {
    let cwd = ::std::env::current_dir().context("Suck your dad.")?;
    Ok(file.strip_prefix(cwd)?.to_path_buf())
}
