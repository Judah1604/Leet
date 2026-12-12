mod cache;
mod fetch_lang;
mod fetch_problem;
mod open_zed;
mod write_problem;

use crate::fetch_problem::fetch_problem;
use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};
use fetch_lang::find_lang;
use inquire::{Confirm, CustomType, Select, Text};
use toml_edit::{DocumentMut, value};
use std::fs;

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
    #[arg(long)]
    config: bool,
    #[arg(long)]
    update: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub directory: String,
    pub default_language: String,
    pub show_description: bool,
    pub open_in_zed: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.update && args.code.is_none() {
        let problems = cache::refresh_cache()?;
        println!("Cached {} problems.", problems.len());
        return Ok(());
    }

    let raw_text = std::fs::read_to_string("config.toml")?;
    let config: Config = toml::from_str(&raw_text)?;

    if args.config {
        println!("Config file: {}", config.directory);
        println!("\n");
        println!("{}", toml::to_string_pretty(&config)?);
        return Ok(());
    }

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

        match fetch_problem(code, &lang, config.open_in_zed, config.show_description, config.directory, args.update) {
            Ok(d) => d,
            Err(_) => {
                println!("Error occured in fetching problem!");
                return Ok(());
            }
        };
    } else {
        let dir_slug = Text::new("New Directory?")
            .with_placeholder("eg: C:/Users/HP/Documents/GitHub/LeetCode")
            .with_help_message("Press Enter to submit")
            .prompt()?;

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

        match fetch_problem(code, &lang, openzed_bool, descrip_slug, dir_slug, args.update) {
            Ok(d) => d,
            Err(_) => {
                println!("Error occured in fetching problem!");
                return Ok(());
            }
        }

        let mut doc = raw_text.parse::<DocumentMut>()?;

        doc["show_description"] = value(descrip_slug);
        doc["default_language"] = value(lang_slug);
        doc["open_in_zed"] = value(openzed_bool);

        fs::write("config.toml", doc.to_string())?;
    }

    Ok(())
}
