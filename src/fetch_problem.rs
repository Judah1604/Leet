use crate::{
    cache::{self, ProblemSummary},
    config::Config,
    fetch_editor::{Editor, find_editor},
    fetch_lang::{Lang, find_lang},
    manage_problems::mark_attempted,
    write_problem::write_problem,
};
use anyhow::Result;
use inquire::Confirm;
use serde_json::{Value, json};
use std::time::Duration;
use termimad::print_text;

pub fn fetch_problem(
    code: u64,
    lang: &&Lang,
    open_editor_bool: bool,
    show_descrip: bool,
    folder_path: String,
    force_update: bool,
    editor: &Editor,
    reuse_editor_window: bool,
) -> Result<()> {
    println!("Fetching data for ID: {}", code);

    let Some(slug) = find_slug(code, force_update)? else {
        println!("No problem found with number {}", code);
        return Ok(());
    };

    let questiondata_query = r#"
        query questionData($titleSlug: String!) {
          question(titleSlug: $titleSlug) {
            questionId
            questionFrontendId
            title
            titleSlug
              difficulty
              content
              codeSnippets { langSlug code }
          }
        }
    "#;

    let resp = gql(questiondata_query, json!({ "titleSlug": slug }))?;
    let q = &resp["data"]["question"];

    let Some(title) = q["title"].as_str() else {
        println!("Failed to parse problem details.");
        return Ok(());
    };

    let difficulty = q["difficulty"].as_str().unwrap_or("Unknown");
    let description = match q["content"].as_str() {
        Some(html) => html2text::from_read(html.as_bytes(), 80).unwrap(),
        None => "(description unavailable, probably a premium problem)".to_string(),
    };
    let Some(snippet) = find_snippet(q, &lang.slug) else {
        println!("No Javascript snippet available for this leetcode");
        return Ok(());
    };

    println!("\nFound LeetCode problem!\n");
    println!("  #{} — {}", code, title);
    println!("  Difficulty: {}\n", difficulty);

    if show_descrip {
        println!("Description:");
        print_text(&description);
    }

    match write_problem(
        code,
        &slug,
        title,
        difficulty,
        &description,
        &snippet,
        &lang.ext,
        &lang.comment,
        open_editor_bool,
        &editor,
        &folder_path,
        reuse_editor_window,
    ) {
        Ok(_ok) => {
            println!(" ");
        }
        Err(err) => {
            println!("Error found in writing to file! {}", err);
        }
    }

    Ok(())
}

const RECENT_REFRESH: Duration = Duration::from_secs(60 * 60);

pub fn find_slug(id: u64, force_update: bool) -> Result<Option<String>> {
    let lookup = |problems: &[cache::ProblemSummary]| {
        problems.iter().find(|p| p.id == id).map(|p| p.slug.clone())
    };

    if !force_update {
        if let Some(problems) = cache::load_cache() {
            if let Some(slug) = lookup(&problems) {
                return Ok(Some(slug));
            }
            let max_id = problems.iter().map(|p| p.id).max().unwrap_or(0);
            let recently_refreshed = cache::cache_age().is_some_and(|age| age < RECENT_REFRESH);
            if id <= max_id || recently_refreshed {
                return Ok(None);
            }
            println!("Problem {id} not in local cache.");
        }
    }

    let problems = cache::refresh_cache()?;
    Ok(lookup(&problems))
}

pub fn gql(query: &str, variables: Value) -> Result<Value> {
    let text = reqwest::blocking::Client::new()
        .post("https://leetcode.com/graphql/")
        .header("Content-Type", "application/json")
        .body(json!({ "query": query, "variables": variables }).to_string())
        .send()?
        .text()?;
    Ok(serde_json::from_str(&text)?)
}

fn find_snippet(q: &Value, lang: &str) -> Option<String> {
    q["codeSnippets"]
        .as_array()?
        .iter()
        .find(|s| s["langSlug"] == lang)
        .and_then(|s| s["code"].as_str())
        .map(String::from)
}

pub fn proceed_with_problem(problem: &ProblemSummary, config: &Config) -> Result<()> {
    let descrip_slug = Confirm::new("Show description?")
        .with_default(true)
        .prompt()?;

    if descrip_slug {
        println!("Description:");
        print_text(&problem.description);
    }

    let open_link = Confirm::new("Do you want to view this problem in your browser?")
        .with_default(false)
        .prompt()?;

    if open_link {
        open::that(format!("https://leetcode.com/problems/{}/", problem.slug))?;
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

        mark_attempted(problem.id, &config)?;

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
