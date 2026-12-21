use anyhow::Result;
use inquire::Confirm;
use serde_json::json;

use crate::{
    cache::{load_cache, refresh_cache},
    config::Config,
    fetch_editor::find_editor,
    fetch_lang::find_lang,
    fetch_problem::{fetch_snippet, gql},
    write_problem::write_problem,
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

    let Some(link) = &resp["data"]["activeDailyCodingChallengeQuestion"]["link"].as_str() else {
        println!("Failed to parse problem link.");
        return Ok(());
    };

    match selected {
        Some(problem) => {
            println!("Found daily problem!");
            println!("  #{} — {}", id, problem.title);
            println!("  Difficulty: {}\n", problem.difficulty);

            let show_description = Confirm::new("Show description?")
                .with_default(true)
                .prompt()?;

            if show_description {
                println!("Description:");
                println!("{}", problem.description);
            }

            let open_link = Confirm::new("Do you want to view this problem in your browser?")
                .with_default(false)
                .prompt()?;

            if open_link {
                open::that(format!("https://leetcode.com{link}"))?;
            }

            let proceed_prompt = Confirm::new("Would you like to proceed with this?")
                .with_default(true)
                .prompt()?;

            if proceed_prompt {
                let Some(lang) = find_lang(&config.default_language) else {
                    anyhow::bail!("Unsupported language: {0}", config.default_language);
                };
                let Some(editor) = find_editor(&config.default_editor) else {
                    anyhow::bail!("Unsupported editor: {0}", config.default_editor);
                };

                let loaded_snippet = fetch_snippet(&problem.slug.to_string(), lang)?;
                let Some(snippet) = loaded_snippet else {
                    println!("Couldnt fetch snippet for problem");
                    return Ok(());
                };

                let reuse_editor_prompt = Confirm::new("Reuse existing editor window?")
                    .with_default(true)
                    .prompt()?;

                match write_problem(
                    id,
                    &problem.slug,
                    &problem.title,
                    &problem.difficulty,
                    &problem.description,
                    &snippet,
                    &lang.ext,
                    &lang.comment,
                    config.open_in_editor,
                    &editor,
                    &config.directory,
                    reuse_editor_prompt,
                ) {
                    Ok(_) => {
                        println!(" ");
                    }
                    Err(err) => {
                        println!("Error found in writing to file! {}", err);
                    }
                }
            } else {
                return Ok(());
            }
        }
        None => {
            println!("Couldn't fetch problem.")
        }
    }

    return Ok(());
}
