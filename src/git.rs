use anyhow::{Context, Result};
use std::sync::LazyLock;

use octocrab::{self, Octocrab, models::repos::Branch};

static OCTOCRAB: LazyLock<Octocrab> = LazyLock::new(|| {
    dotenv::dotenv().ok();

    let token = match ::std::env::var("GH_API_TOKEN") {
        Ok(token) => token,
        Err(_) => return Default::default(),
    };

    Octocrab::builder()
        .personal_token(token)
        .build()
        .unwrap_or_default()
});

fn get_local_repo() -> Result<git2::Repository> {
    git2::Repository::open(".").context(format!(
        "Unable to locate repository from {}",
        ::std::env::current_dir()
            .context("Could not find current dir. What the fuck are you doing?")?
            .display()
    ))
}

pub fn find_all_branches() -> Result<Vec<String>> {
    let repo = get_local_repo()?;

    Ok(repo
        .references_glob("refs/heads/*")?
        .map(|res| res.context("Encountered corrupted git reference."))
        .collect::<Result<Vec<git2::Reference>>>()?
        .into_iter()
        .filter_map(|r| {
            r.name()
                .map(|r| r.strip_prefix("refs/heads/").unwrap().to_string())
        })
        .filter(|name| name != "main")
        .collect())
}
