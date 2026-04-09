use anyhow::{Context, Result};
use std::sync::LazyLock;

#[cfg(feature = "tomfoolery")]
use crate::tomfoolery::handle_not_in_repo;
use octocrab::{self, Octocrab, models::repos::Branch};
use parse_git_url::GitUrl;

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
    let result = git2::Repository::open(".").context(format!(
        "Unable to locate repository from {}",
        ::std::env::current_dir()
            .context("Could not find current dir. What the fuck are you doing?")?
            .display()
    ));

    #[cfg(feature = "tomfoolery")]
    {
        if result.is_err() {
            handle_not_in_repo()?;
        }
    }

    result
}

fn repo_designators() -> Result<(String, String)> {
    let repo = get_local_repo()?;

    let target = {
        if let Ok(remote) = repo.find_remote("upstream") {
            remote
        } else {
            repo.find_remote("origin")
                .context("No origin or upstream remote found")?
        }
    };

    let remote_name = target
        .name()
        .expect("Guaranteed when selected by find_remote");
    let url = {
        match target.url() {
            Some(url) => url,
            None => return Err(anyhow::anyhow!("No url found on remote {remote_name}")),
        }
    };

    let parsed =
        GitUrl::parse(url).context(format!("URL for remote {remote_name} was malformed."))?;

    if parsed.host.is_none_or(|h| h != "github.com") {
        eprintln!(
            "Warning: This tool is only intended to work for repositories built with GitHub and will almost certainly fail soon."
        );
    }

    if let (Some(owner), name) = (parsed.owner, parsed.name) {
        Ok((owner, name))
    } else {
        Err(anyhow::anyhow!("Unable to determine repository ownership."))
    }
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

pub async fn is_branch_merged(branch: String) -> Result<bool> {
    let designators = repo_designators()?;

    let pulls = OCTOCRAB
        .pulls(designators.0, designators.1)
        .list()
        .head(&branch)
        .send()
        .await?;

    if pulls.total_count.unwrap_or_default() == 0 {
        print!("No PR found for {branch}. Delete local copy anyways? (y/N) ");
        let mut response = String::new();

        loop {
            std::io::stdin().read_line(&mut response)?;
            if []
        }
    }

    Ok(pulls.into_iter().all(|pr| pr.merged.unwrap_or_default()))
}
