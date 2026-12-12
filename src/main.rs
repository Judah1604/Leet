mod fetchdata;
mod fetchlang;
mod openzed;

use crate::fetchdata::fetch_data;
use anyhow::Result;
use clap::Parser;
use fetchlang::find_lang;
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
    lang: Option<String>
}

fn main() -> Result<()> {
    let args = Args::parse();

    let code = match args.code {
        Some(c) => c,
        None => CustomType::<u64>::new("Problem number?")
            .with_error_message("Please enter a number")
            .prompt()?,
    };

    let lang_slug = match args.lang {
        Some(l) => l,
        None => Select::new(
            "Language?",
            vec![
                "javascript",
                "rust",
                "python3",
                "c++",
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

    let decrip_slug = Confirm::new("Show description after fetching?")
        .with_default(true)
        .prompt()?;
    
    let openzed_bool = Confirm::new("Open file in Zed?")
        .with_default(true)
        .prompt()?;

    println!("Fetching data for ID: {}", code);

    println!("{}", decrip_slug);

    match fetch_data(code, &lang, openzed_bool)? {
        Some(problem) => {
            println!("\nFound LeetCode problem!\n");
            println!("  #{} — {}", problem.id, problem.title);
            println!("  Difficulty: {}\n", problem.difficulty);

            if decrip_slug {
                println!("Description:");
                println!("{}", problem.description);
            }
        }
        None => {
            println!("Problem {} not found.", code);
        }
    }

    Ok(())
}
