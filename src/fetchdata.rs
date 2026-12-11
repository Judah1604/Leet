use serde_json::{Value, json};
use std::error::Error;

pub struct Problem {
    pub id: u64,
    pub title: String,
    pub difficulty: String,
}

pub fn fetch_data(code: u64) -> Result<Option<Problem>, Box<dyn Error>> {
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

    Ok(Some(Problem {
        id: code,
        title: title.to_string(),
        difficulty: difficulty.to_string(),
    }))
}

const LIST_QUERY: &str = r#"
query problemsetQuestionList($categorySlug: String, $limit: Int, $skip: Int, $filters: QuestionListFilterInput) {
  problemsetQuestionList: questionList(categorySlug: $categorySlug, limit: $limit, skip: $skip, filters: $filters) {
    questions: data { frontendQuestionId: questionFrontendId titleSlug }
  }
}"#;

fn find_slug(id: u64) -> Result<Option<String>, Box<dyn Error>> {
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

fn gql(query: &str, variables: Value) -> Result<Value, Box<dyn Error>> {
    let text = reqwest::blocking::Client::new()
        .post("https://leetcode.com/graphql/")
        .header("Content-Type", "application/json")
        .body(json!({ "query": query, "variables": variables }).to_string())
        .send()?
        .text()?;
    Ok(serde_json::from_str(&text)?)
}
