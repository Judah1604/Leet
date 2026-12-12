mod fetchdata;

use crate::fetchdata::fetch_data;
use anyhow::Result;
use clap::Parser;
use inquire::{CustomType, Select};
// use serde::{Deserialize, Serialize};
// use std::path::PathBuf;

// #[derive(Serialize, Deserialize)]
// struct Config {
//     dir: PathBuf,
//     lang: String,
// }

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

fn main() -> Result<()> {
    let args = Args::parse();

    let code = match args.code {
        Some(c) => c,
        None => CustomType::<u64>::new("Problem number?")
            .with_error_message("Please enter a number")
            .prompt()?,
    };

    let lang = match args.lang {
        Some(l) => l,
        None => Select::new("Language?", vec!["javascript", "rust", "python3", "cpp"])
            .prompt()?
            .to_string(),
    };

    println!("Fetching data for ID: {}", code);

    match fetch_data(code, &lang)? {
        Some(problem) => {
            println!("\nFound LeetCode problem!\n");
            println!("  #{} — {}", problem.id, problem.title);
            println!("  Difficulty: {}\n", problem.difficulty);

            println!("Description:");
            println!("{}", problem.description);
            println!("\n This problem  would be written in a file.");
        }
        None => {
            println!("Problem {} not found.", code);
        }
    }

    Ok(())
}
