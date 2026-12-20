use crate::{
    cache::{load_cache, refresh_cache},
    config::Config,
    fetch_editor::find_editor,
    fetch_lang::{Lang, find_lang},
    fetch_problem::{find_snippet, gql},
    manage_problems::load_problems,
    write_problem::write_problem,
};
use anyhow::Result;
use inquire::Confirm;
use rand::seq::IndexedRandom;
use serde_json::json;
use termimad::print_text;

pub fn fetch_random(filter: String, config: &Config) -> Result<()> {
    let (_, progress) = load_problems(config)?;

    let problems = match load_cache() {
        Some(problems) => problems
            .into_iter()
            .filter(|p| !progress.attempted.contains(&p.id))
            .collect(),
        None => {
            println!("Cache missing or invalid. Refreshing...");
            refresh_cache()?
        }
    };
    let selected;

    if filter == "all" {
        selected = problems.choose(&mut rand::rng());
    } else {
        let filtered: Vec<_> = problems.iter().filter(|p| p.difficulty == filter).collect();
        selected = filtered.choose(&mut rand::rng()).copied();
    }

    match selected {
        Some(problem) => {
            println!("\nFound LeetCode problem!\n");
            println!("  #{} — {}", problem.id, problem.title);
            println!("  Difficulty: {}\n", problem.difficulty);

            let descrip_slug = Confirm::new("Show description?")
                .with_default(true)
                .prompt()?;

            if descrip_slug {
                println!("Description:");
                print_text(&problem.description);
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

                let loaded_snippet = fetch_snippet(&problem.slug, lang)?;
                let Some(snippet) = loaded_snippet else {
                    println!("Couldnt fetch snippet for problem");
                    return Ok(());
                };

                let reuse_editor_prompt = Confirm::new("Reuse existing editor window?")
                    .with_default(true)
                    .prompt()?;

                match write_problem(
                    problem.id,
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
            println!("Couldn't find a random probem.")
        }
    }
    return Ok(());
}

fn fetch_snippet(slug: &String, lang: &Lang) -> Result<Option<String>> {
    let snippet_query = r#"
        query questionData($titleSlug: String!) {
          question(titleSlug: $titleSlug) {
              codeSnippets { langSlug code }
          }
        }
    "#;

    let resp = gql(snippet_query, json!({ "titleSlug": slug }))?;
    let q = &resp["data"]["question"];

    Ok(find_snippet(q, &lang.slug))
}
