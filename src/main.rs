mod fetchdata;

use clap::Parser;
use std::error::Error;

use crate::fetchdata::fetch_data;

#[derive(Parser, Debug)]
#[command(
    name = "lc",
    version,
    about = "Your local LeetCode workspace companion."
)]
struct Args {
    /// Problem number
    code: u64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let code = args.code;

    println!("Fetching data for ID: {}", code);

    match fetch_data(code)? {
        Some(problem) => {
            println!(
                "#{}: {} [{}]",
                problem.id, problem.title, problem.difficulty
            );
        }
        None => {
            println!("Problem {} not found.", code);
        }
    }

    Ok(())
}
