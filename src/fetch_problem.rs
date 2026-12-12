use crate::{cache, fetch_lang::Lang, write_problem::write_problem};
use anyhow::Result;
use serde_json::{Value, json};
use std::time::Duration;

pub fn fetch_problem(
    code: u64,
    lang: &&Lang,
    openzed_bool: bool,
    show_descrip: bool,
    folder_path: String,
    force_update: bool,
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
        println!("{}", description);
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
        openzed_bool,
        &folder_path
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

/// Don't re-download for an unknown id if the cache is newer than this.
const RECENT_REFRESH: Duration = Duration::from_secs(60 * 60);

/// Looks up a problem's slug in the local cache. The full list is downloaded
/// once if the cache is missing, `force_update` is set, or the id might be a
/// newly released problem (above the highest cached id, and the cache wasn't
/// refreshed within the last hour).
fn find_slug(id: u64, force_update: bool) -> Result<Option<String>> {
    let lookup = |problems: &[cache::ProblemSummary]| {
        problems.iter().find(|p| p.id == id).map(|p| p.slug.clone())
    };

    if !force_update {
        if let Some(problems) = cache::load_cache() {
            if let Some(slug) = lookup(&problems) {
                return Ok(Some(slug));
            }
            // Ids are sequential, so a gap below the max isn't a new problem.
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
