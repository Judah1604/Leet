use crate::{
    cache::{ProblemSummary, load_cache, refresh_cache}, config::Config, fetch_problem::proceed_with_problem,
};
use anyhow::{Context, Result};
use inquire::Select;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{read_dir, read_to_string, remove_file, write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(default)]
pub struct Problems {
    pub attempted: Vec<u64>,
    pub solved: Vec<u64>,
}

pub fn load_problems(config: &Config) -> Result<(PathBuf, Problems)> {
    let path = Path::new(&config.directory).join("problems.toml");

    let problems = match read_to_string(&path) {
        Ok(raw) => toml::from_str::<Problems>(&raw)
            .with_context(|| format!("Couldn't parse {}", path.display()))?,

        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let problems = Problems::default();

            write(&path, toml::to_string_pretty(&problems)?)?;

            problems
        }

        Err(e) => {
            return Err(e).with_context(|| format!("Couldn't read {}", path.display()));
        }
    };

    Ok((path, problems))
}

pub fn sync_problems(config: &Config) -> Result<()> {
    println!("Scanning workspace...");

    let mut attempted: HashSet<u64> = HashSet::new();

    let mut files_count = 0;

    for entry in read_dir(&config.directory)? {
        let path = entry?.path();

        if !path.is_file() {
            continue;
        } else {
            let id = path
                .file_stem()
                .and_then(|name| name.to_str())
                .and_then(|name| name.split('-').next())
                .and_then(|id| id.parse::<u64>().ok());

            if let Some(id) = id {
                attempted.insert(id);
                files_count += 1;
            }
        }
    }

    let (problems_path, problems) = load_problems(config)?;

    let mut updated: Vec<u64> = attempted.into_iter().collect();
    updated.sort_unstable();

    let content = Problems {
        attempted: updated,
        solved: problems.solved,
    };

    if problems.attempted == content.attempted {
        println!("Attempted log is up to date! Nothing to overwrite.");
    } else {
        println!("Found {} problem files!", files_count);
        write(&problems_path, &toml::to_string_pretty(&content)?)?;

        println!("{} has been updated successfully!", problems_path.display());
        println!("Sync Complete.");
    }

    return Ok(());
}

pub fn mark_solved(id: u64, config: &Config) -> Result<()> {
    let (path, mut problems) = load_problems(config)?;

    if problems.solved.contains(&id) {
        println!("Problem {id} is already marked as solved.");
        return Ok(());
    }

    problems.solved.push(id);
    problems.solved.sort_unstable();

    if !problems.attempted.contains(&id) {
        problems.attempted.push(id);
        problems.attempted.sort_unstable();
    }

    save_problems(&path, &problems)?;

    Ok(())
}

pub fn mark_unsolved(id: u64, config: &Config) -> Result<()> {
    let (problems_path, mut problems) = load_problems(config)?;

    if problems.solved.contains(&id) {
        problems.solved.retain(|&x| x != id);

        save_problems(&problems_path, &problems)?;
        println!("Problem {} has been removed from your solved list.", id);
    } else {
        println!(
            "The problem you are trying to remove isn't in your solved list, run lc --list to view your problem list."
        );
    }

    return Ok(());
}

pub fn mark_attempted(id: u64, config: &Config) -> Result<()> {
    let (path, mut problems) = load_problems(config)?;

    if !problems.attempted.contains(&id) {
        problems.attempted.push(id);
        problems.attempted.sort_unstable();
        problems.attempted.dedup();

        save_problems(&path, &problems)?;
    }

    Ok(())
}

fn save_problems(path: &Path, problems: &Problems) -> Result<()> {
    write(path, toml::to_string_pretty(problems)?)
        .with_context(|| format!("Couldn't write {}", path.display()))?;

    Ok(())
}

pub fn list_problems(config: &Config, filter: String) -> Result<()> {
    let (_, problems) = load_problems(config)?;
    let mut seen = HashSet::new();

    if filter == "attempted" {
        for entry in read_dir(&config.directory)? {
            let path = entry?.path();

            if !path.is_file() {
                continue;
            }

            let problem = path
                .file_stem()
                .and_then(|name| name.to_str())
                .and_then(|name| name.split_once('-'));

            if let Some((id, title)) = problem {
                if let Ok(id) = id.parse::<u64>() {
                    if !seen.insert(id) {
                        continue;
                    }
                    let title = title.replace('-', " ");

                    let status = if problems.solved.contains(&id) {
                        "✓"
                    } else {
                        "○"
                    };

                    println!("{status} {id:<6} {title}");
                }
            }
        }
    } else if filter == "solved" {
        for entry in read_dir(&config.directory)? {
            let path = entry?.path();

            if !path.is_file() {
                continue;
            }

            let problem = path
                .file_stem()
                .and_then(|name| name.to_str())
                .and_then(|name| name.split_once('-'));

            if let Some((id, title)) = problem {
                if let Ok(id) = id.parse::<u64>() {
                    if !seen.insert(id) {
                        continue;
                    }
                    let title = title.replace('-', " ");

                    if problems.solved.contains(&id) {
                        println!("✓ {id:<6} {title}");
                    }
                }
            }
        }
    } else if filter == "unsolved" {
        for entry in read_dir(&config.directory)? {
            let path = entry?.path();

            if !path.is_file() {
                continue;
            }

            let problem = path
                .file_stem()
                .and_then(|name| name.to_str())
                .and_then(|name| name.split_once('-'));

            if let Some((id, title)) = problem {
                if let Ok(id) = id.parse::<u64>() {
                    if !seen.insert(id) {
                        continue;
                    }
                    let title = title.replace('-', " ");

                    if problems.attempted.contains(&id) && !problems.solved.contains(&id) {
                        println!("○ {id:<6} {title}");
                    }
                }
            }
        }
    }

    Ok(())
}

pub fn delete_problem(id: u64, config: &Config) -> Result<()> {
    let (problems_path, mut problems) = load_problems(config)?;

    if problems.attempted.contains(&id) {
        problems.attempted.retain(|&x| x != id);
        problems.solved.retain(|&x| x != id);

        for entry in read_dir(&config.directory)? {
            let path = entry?.path();

            if !path.is_file() {
                continue;
            } else {
                let problem_id = path
                    .file_stem()
                    .and_then(|name| name.to_str())
                    .and_then(|name| name.split('-').next())
                    .and_then(|id| id.parse::<u64>().ok());

                if let Some(problem_id) = problem_id {
                    if problem_id == id {
                        remove_file(&path)?;
                    }
                }
            }
        }

        save_problems(&problems_path, &problems)?;
        println!("Problem {} has been removed from your list.", id);
    } else {
        println!(
            "The problem you are trying to remove isn't in your list, run lc --list to view your problem list."
        );
    }

    return Ok(());
}

struct Choice {
    text: String,
    problem: ProblemSummary,
}

impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

pub fn search_problems(query: String, difficulty: String, limit: usize, config: &Config) -> Result<()> {
    let query = query.to_lowercase();

    let results: Vec<_>;

    if difficulty == "all" {
        results = match load_cache() {
            Some(problems) => problems
                .iter()
                .cloned()
                .filter(|p| p.title.to_lowercase().contains(&query))
                .take(limit)
                .collect(),
            None => {
                println!("Cache missing or invalid. Refreshing...");
                refresh_cache()?
            }
        };
    } else {
        results = match load_cache() {
            Some(problems) => problems
                .iter()
                .cloned()
                .filter(|p| p.title.to_lowercase().contains(&query) && p.difficulty == difficulty)
                .take(limit)
                .collect(),
            None => {
                println!("Cache missing or invalid. Refreshing...");
                refresh_cache()?
            }
        };
    }

    // println!("{:?}", results);
    let results_len = results.len();

    if results_len == 0 {
        println!("Found zero results for {}.", query);
    } else {
        println!("Found {results_len} results for {}.", query);
        let mut choices: Vec<Choice> = Vec::new();

        for result in results {
            let text = format!("{}: {:04}-{}", result.difficulty, result.id, result.title);
            let item = Choice {
                text: text,
                problem: result,
            };
            choices.push(item);
        }

        let selected_problem = Select::new(
            "Which would you like to work on?",
            choices,
        )
        .prompt()?;

        proceed_with_problem(&selected_problem.problem, config)?;
    }

    return Ok(());
}
