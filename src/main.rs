use anyhow::Result;

use crate::git::find_all_branches;

mod git;
mod tomfoolery;

#[tokio::main]
async fn main() -> Result<()> {
    let branches = find_all_branches()?;

    unimplemented!()
}
