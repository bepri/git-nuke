use std::error::Error;
use anyhow::{Result, Context as _};

#[derive(Display, Debug)]
enum ChoiceError {
    UnrecognizedChoice,
    NoChoice,
}

impl Error for ChoiceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        None
    }
}

pub enum Choice {
    YES,
    NO,
}

impl Into<bool> for Choice {
    fn into(self) -> bool {
        match self {
            Choice::YES => true,
            Choice::NO => false,
        }
    }
}

impl TryFrom<String> for Choice {
    fn try_from(value: String) -> Result<Choice> {
        match value.to_lowercase().as_ref() {
            "y" | "yes" => Ok(Choice::YES),
            "n" | "no" => Ok(Choice::NO),
            "" => anyhow::bail!()
            _ => anyhow::bail!("Unknown choice: {}", value),
        }
    }
}

fn confirm(message: impl ToString, default: Choice) -> Result<Choice> {
    let def_str = match default {
        Choice::YES => "[Y/n]",
        Choice::NO => "[y/N]",
    };


    let mut response = String::new();
    loop {
        print!("{} {} ", message.to_string(), def_str);
        std::io::stdin().read_line(&mut response).context("Unable to read from stdin")?;
        if response.trim().to_lowercase()
    }
}