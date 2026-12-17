use anyhow::Result;
use serde_json::{Value, json};
use num_format::{Locale, ToFormattedString};

pub fn fetch_stats(username: String) -> Result<()> {
    let query = r#"
        query($username: String!) {
			matchedUser(username: $username) {
				username
				profile {
					ranking
				}
				submitStats: submitStatsGlobal {
					acSubmissionNum {
						difficulty
						count
					}
				}
			}
		}
    "#;
    let resp = gql(query, json!({ "username": username }))?;
    let user = &resp["data"]["matchedUser"];
    // println!("{resp:#}");

    println!("Fetching user stats...");
    println!("");
    println!("Username: {username}");
    let Some(ranking_num) = user["profile"]["ranking"].as_i64()else {
        println!("Failed to parse user profile.");
        return Ok(());
    };
    let ranking = ranking_num.to_formatted_string(&Locale::en);
    println!("Ranking: {ranking}");

    let submissions = user["submitStats"]["acSubmissionNum"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Submission stats not found"))?;
    
    for item in submissions {
        let difficulty = item["difficulty"].as_str().unwrap_or("Unknown");
        let count = item["count"].as_u64().unwrap_or(0);
    
        println!("{difficulty}: {count}");
    }
    
    
    Ok(())
}

fn gql(query: &str, variables: Value) -> Result<Value> {
    let resp = reqwest::blocking::Client::new()
        .post("https://leetcode.com/graphql/")
        .json(&json!({
            "query": query,
            "variables": variables
        }))
        .send()?;

    let text = resp.text()?;

    Ok(serde_json::from_str(&text)?)
}
