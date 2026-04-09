use anyhow::Result;

use crate::git::{find_all_branches, is_branch_merged};

mod git;
#[cfg(feature = "tomfoolery")]
mod tomfoolery;
mod utils;

#[tokio::main]
async fn main() -> Result<()> {
    let branches = find_all_branches()?;
    for branch in branches {
        is_branch_merged(branch).await?;
    }

    unimplemented!()
}
