use std::{ops::Index as _, path::PathBuf};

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

        loop {
            print!(
                "Would you like to delete {} instead? (Y/n)",
                unnecessary_file.path()
            )
        }
        ::std::io::stdin().read_line(&mut response)?;
    }

    Ok(())
}

fn get_user_response(file: PathBuf) -> bool {
    loop {
        print!("Would you like to ")
    }
}

fn make_relative(file: PathBuf) -> Result<PathBuf> {
    let cwd = ::std::env::current_dir().context("Suck your dad.")?;
}
