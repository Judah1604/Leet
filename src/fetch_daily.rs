use anyhow::Result;
use serde_json::json;

use crate::{
    cache::{load_cache, refresh_cache},
    config::Config,
    fetch_problem::{gql, proceed_with_problem},
};

pub fn fetch_daily(config: &Config) -> Result<()> {
    println!("Fetching daily problem...");

    let snippet_query = r#"
        query dailyChallenge {
            activeDailyCodingChallengeQuestion {
                link
                question {
                    questionFrontendId
                }
            }
        }
    "#;

    let resp = gql(snippet_query, json!({ "": "" }))?;
    let q = &resp["data"]["activeDailyCodingChallengeQuestion"]["question"];
    let Some(id) = q["questionFrontendId"]
        .as_str()
        .and_then(|s| s.parse::<u64>().ok())
    else {
        anyhow::bail!("Invalid problem ID");
    };
    // println!("{:?}", resp);

    let problems = match load_cache() {
        Some(problems) => problems,
        None => {
            println!("Cache missing or invalid. Refreshing...");
            refresh_cache()?
        }
    };

    let selected = problems.iter().find(|p| p.id == id);

    match selected {
        Some(problem) => {
            println!("Found daily problem!");
            println!("  #{} — {}", id, problem.title);
            println!("  Difficulty: {}\n", problem.difficulty);

            proceed_with_problem(problem, config)?;
        }
        None => {
            println!("Couldn't fetch problem.")
        }
    }

    return Ok(());
}
