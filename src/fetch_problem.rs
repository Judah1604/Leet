use crate::{fetch_lang::Lang, write_problem::write_problem};
use anyhow::Result;
use serde_json::{Value, json};

pub struct Problem {
    pub id: u64,
    pub title: String,
    pub difficulty: String,
    pub description: String,
}

const LIST_QUERY: &str = r#"
query problemsetQuestionList($categorySlug: String, $limit: Int, $skip: Int, $filters: QuestionListFilterInput) {
  problemsetQuestionList: questionList(categorySlug: $categorySlug, limit: $limit, skip: $skip, filters: $filters) {
    questions: data { frontendQuestionId: questionFrontendId titleSlug }
  }
}"#;

pub fn fetch_data(code: u64, lang: &&Lang, openzed_bool: bool) -> Result<Option<Problem>> {
    let Some(slug) = find_slug(code)? else {
        println!("No problem found with number {}", code);
        return Ok(None);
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
        return Ok(None);
    };

    let difficulty = q["difficulty"].as_str().unwrap_or("Unknown");
    let description = match q["content"].as_str() {
        Some(html) => html2text::from_read(html.as_bytes(), 80).unwrap(),
        None => "(description unavailable, probably a premium problem)".to_string(),
    };
    let Some(snippet) = find_snippet(q, &lang.slug) else {
        println!("No Javascript snippet available for this leetcode");
        return Ok(None);
    };

    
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
    ) {
        Ok(_ok) => {
            println!(" ");
        }
        Err(err) => {
            println!("Error found in writing to file! {}", err);
        }
    }

    Ok(Some(Problem {
        id: code,
        title: title.to_string(),
        difficulty: difficulty.to_string(),
        description: description,
    }))
}

fn find_slug(id: u64) -> Result<Option<String>> {
    let wanted = id.to_string();
    let mut skip = 0;
    loop {
        let resp = gql(
            LIST_QUERY,
            json!({ "categorySlug": "", "skip": skip, "limit": 100, "filters": {} }),
        )?;
        let Some(questions) = resp["data"]["problemsetQuestionList"]["questions"].as_array() else {
            return Ok(None);
        };
        if questions.is_empty() {
            return Ok(None); // ran out of problems
        }
        for q in questions {
            if q["frontendQuestionId"] == wanted.as_str() {
                return Ok(q["titleSlug"].as_str().map(String::from));
            }
        }
        skip += 100;
    }
}

fn gql(query: &str, variables: Value) -> Result<Value> {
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
