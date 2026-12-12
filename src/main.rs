mod fetch_lang;
mod fetch_problem;
mod open_zed;
mod write_problem;

use crate::fetch_problem::fetch_problem;
use anyhow::Result;
use clap::Parser;
use fetch_lang::find_lang;
use inquire::{Confirm, CustomType, Select};

#[derive(Parser, Debug)]
#[command(
    name = "lc",
    version,
    about = "Your local LeetCode workspace companion."
)]
struct Args {
    code: Option<u64>,
    #[arg(short, long)]
    lang: Option<String>,
}

#[derive(serde::Deserialize)]
pub struct Config {
    pub directory: String,
    pub default_language: String,
    pub show_description: bool,
    pub open_in_zed: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let raw_text = std::fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&raw_text)?;

    let code = match args.code {
        Some(c) => c,
        None => CustomType::<u64>::new("Problem number?")
            .with_error_message("Please enter a number")
            .prompt()?,
    };

    let config_slug = Confirm::new("Use previous configuration?")
        .with_default(true)
        .prompt()?;

    if config_slug {
        let Some(lang) = find_lang(&config.default_language) else {
            anyhow::bail!("Unsupported language: {0}", config.default_language);
        };

        match fetch_problem(code, &lang, config.open_in_zed, config.show_description) {
            Ok(d) => d,
            Err(_) => {
                println!("Error occured in fetching problem!");
                return Ok(());
            }
        };
    } else {
        let lang_slug = match args.lang {
            Some(l) => l,
            None => Select::new(
                "Language?",
                vec![
                    "javascript",
                    "rust",
                    "python3",
                    "cpp",
                    "java",
                    "golang",
                    "c",
                ],
            )
            .prompt()?
            .to_string(),
        };

        let Some(lang) = find_lang(&lang_slug) else {
            anyhow::bail!("Unsupported language: {lang_slug}");
        };

        let descrip_slug = Confirm::new("Show description after fetching?")
            .with_default(true)
            .prompt()?;

        let openzed_bool = Confirm::new("Open file in Zed?")
            .with_default(true)
            .prompt()?;

        match fetch_problem(code, &lang, openzed_bool, descrip_slug) {
            Ok(d) => d,
            Err(_) => {
                println!("Error occured in fetching problem!");
                return Ok(());
            }
        }
    }

    Ok(())
}
