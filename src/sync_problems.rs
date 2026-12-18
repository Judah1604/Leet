use crate::config::Config;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs::{read_dir, write},
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize, Debug)]
struct Problems {
    attempted: Vec<u64>,
}
fn load_problems(config: &Config) -> Result<Option<(PathBuf, Problems)>> {
    let problems_path = Path::new(&config.directory).join("problems.toml");
    let raw = match std::fs::read_to_string(&problems_path) {
        Ok(raw) => raw,
        Err(e) => {
            return Err(e).with_context(|| format!("Couldn't read {}", problems_path.display()));
        }
    };
    let problems: Problems = toml::from_str(&raw)
        .with_context(|| format!("Couldn't parse {}", problems_path.display()))?;

    Ok(Some((problems_path, problems)))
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

    let content = Problems {
        attempted: attempted.into_iter().collect(),
    };

    let loaded = load_problems(&config)?;

    let (problems_path, problems) = match loaded {
        Some((problems_path, problems)) => (problems_path, problems),
        None => {
            let problems_path = Path::new(&config.directory).join("problems.toml");
            let raw = match std::fs::read_to_string(&problems_path) {
                Ok(raw) => raw,
                Err(e) => {
                    return Err(e)
                        .with_context(|| format!("Couldn't read {}", problems_path.display()));
                }
            };
            let problems: Problems = toml::from_str(&raw)
                .with_context(|| format!("Couldn't parse {}", problems_path.display()))?;

            (problems_path, problems)
        }
    };

    write(&problems_path, &toml::to_string_pretty(&content)?)?;

    if problems.attempted == content.attempted {
        println!("Attempted log is up to date! Nothing to overwrite");
    } else {
        println!("Found {} problem files!", files_count);

        println!("{} has been updated successfully!", problems_path.display());
        println!("Sync Complete.");
    }

    return Ok(());
}

pub fn mark_solved(id: u64) -> Result<()> {
    return Ok(());
}
