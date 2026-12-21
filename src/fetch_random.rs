use crate::{
    cache::{load_cache, refresh_cache},
    config::Config,
    fetch_problem::proceed_with_problem,
    manage_problems::load_problems,
};
use anyhow::Result;
use rand::seq::IndexedRandom;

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

            proceed_with_problem(problem, config)?;
        }
        None => {
            println!("Couldn't find a random probem.")
        }
    }
    return Ok(());
}
