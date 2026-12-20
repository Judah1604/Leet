use crate::fetch_problem::gql;
use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::Write;
use std::path::PathBuf;
use std::time::Duration;

const LIST_QUERY: &str = r#"
query problemsetQuestionList($categorySlug: String, $limit: Int, $skip: Int, $filters: QuestionListFilterInput) {
  problemsetQuestionList: questionList(categorySlug: $categorySlug, limit: $limit, skip: $skip, filters: $filters) {
    questions: data { frontendQuestionId: questionFrontendId titleSlug title difficulty, content }
  }
}"#;

const PAGE_SIZE: u64 = 100;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ProblemSummary {
    pub id: u64,
    pub slug: String,
    pub title: String,
    pub difficulty: String,
    pub description: String,
}

fn cache_path() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join("lc").join("problems.json"))
}

/// Returns the cached problem list, or None if it's missing or unreadable.
pub fn load_cache() -> Option<Vec<ProblemSummary>> {
    let text = std::fs::read_to_string(cache_path()?).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save_cache(problems: &[ProblemSummary]) -> Result<()> {
    let path = cache_path().context("Could not determine the cache directory")?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("Could not create {}", dir.display()))?;
    }
    std::fs::write(&path, serde_json::to_string(problems)?)
        .with_context(|| format!("Could not write {}", path.display()))?;
    Ok(())
}

/// Pages through the full LeetCode problem list.
pub fn fetch_all_problems() -> Result<Vec<ProblemSummary>> {
    let mut problems = Vec::new();
    let mut skip = 0;
    loop {
        let resp = gql(
            LIST_QUERY,
            json!({ "categorySlug": "", "skip": skip, "limit": PAGE_SIZE, "filters": {} }),
        )?;
        let Some(questions) = resp["data"]["problemsetQuestionList"]["questions"].as_array() else {
            // Don't hand back a partial list as if it were complete.
            bail!("Unexpected response from LeetCode while fetching the problem list");
        };
        if questions.is_empty() {
            break;
        }
        problems.extend(questions.iter().filter_map(|q| {
            Some(ProblemSummary {
                id: q["frontendQuestionId"].as_str()?.parse().ok()?,
                slug: q["titleSlug"].as_str()?.to_string(),
                title: q["title"].as_str()?.to_string(),
                difficulty: q["difficulty"].as_str()?.to_string(),
                description: {
                    match q["content"].as_str() {
                        Some(html) => html2text::from_read(html.as_bytes(), 80).unwrap(),
                        None => "(description unavailable, probably a premium problem)".to_string(),
                    }
                },
            })
        }));
        print!("\rFetched {} problems...", problems.len());
        let _ = std::io::stdout().flush();
        skip += PAGE_SIZE;
    }
    println!();

    if problems.is_empty() {
        bail!("LeetCode returned no problems");
    }
    Ok(problems)
}

/// How long ago the cache file was last written, if it exists.
pub fn cache_age() -> Option<Duration> {
    let modified = std::fs::metadata(cache_path()?).ok()?.modified().ok()?;
    modified.elapsed().ok()
}

/// Downloads the full list and writes it to the cache.
pub fn refresh_cache() -> Result<Vec<ProblemSummary>> {
    println!("Updating problem cache...");
    let problems = fetch_all_problems()?;
    save_cache(&problems)?;
    Ok(problems)
}
