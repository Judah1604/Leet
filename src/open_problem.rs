use crate::{
    cache::{ProblemSummary, load_cache, refresh_cache},
    config::Config,
    fetch_editor::find_editor,
    fetch_lang::find_lang,
    manage_problems::load_problems,
    open_editor::open_in_editor,
};
use anyhow::{Context, Result};
use inquire::{Confirm, Select};
use std::{fs::read_dir, path::PathBuf};

struct Choice {
    text: String,
    ext: String
}

impl std::fmt::Display for Choice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.text)
    }
}

pub fn open_problem(id: u64, filter: String, config: &Config) -> Result<()> {
    let problems = match load_cache() {
        Some(problems) => problems,
        None => {
            println!("Cache missing or invalid. Refreshing...");
            refresh_cache()?
        }
    };

    let problem = problems
        .iter()
        .find(|p| p.id == id)
        .with_context(|| format!("Problem {id} not found in cache"))?;

    if filter == "browser" {
        let url = format!("https://leetcode.com/problems/{}/", &problem.slug);
        open::that(url)?;
    } else if filter == "editor" {
        let (_, progress) = load_problems(config)?;
        if !progress.attempted.contains(&problem.id) {
            println!(
                "You haven't attempted problem {} to be able to open it in your editor.",
                problem.id
            );
            return Ok(());
        }

        let mut file_exts: Vec<String> = Vec::new();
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

                let extension = path.extension().and_then(|ext| ext.to_str());

                if let Some(problem_id) = problem_id {
                    if problem.id == problem_id {
                        if let Some(extension) = extension {
                            file_exts.push(extension.to_string());
                        }
                    }
                }
            }
        }

        let dir = PathBuf::from(&config.directory);

        if file_exts.len() == 1 {
            if let Some(first) = file_exts.first() {
                run_open(first, dir, problem, config)?;
            }
        } else {
            println!("Found more than one file for this particular problem.");
            let mut choices: Vec<Choice> = Vec::new();

            for ext in file_exts {
                let Some(lang) = find_lang(&ext) else {
                    anyhow::bail!("Unsupported language: {0}", &ext);
                };
                let text = format!("{} — {:04}-{}.{}", lang.slug, problem.id, problem.slug, ext);
                let item = Choice { text: text, ext: ext};
                choices.push(item);
            }

            let selected_problem = Select::new(
                "What file should be opened?",
                choices,
            )
            .prompt()?;

            let ext = selected_problem.ext;

            run_open(&ext, dir, problem, config)?;
        }
    }
    return Ok(());
}

fn run_open(lang: &str, dir: PathBuf, problem: &ProblemSummary, config: &Config) -> Result<()> {
    let Some(lang) = find_lang(&lang) else {
        anyhow::bail!("Unsupported language: {0}", &lang);
    };

    let path = dir.join(format!("{:04}-{}.{}", problem.id, problem.slug, &lang.ext));

    let Some(editor) = find_editor(&config.default_editor) else {
        anyhow::bail!("Unsupported editor: {0}", config.default_editor);
    };

    let reuse_editor_prompt = Confirm::new("Reuse existing editor window?")
        .with_default(true)
        .prompt()?;

    open_in_editor(&path, &editor, reuse_editor_prompt);

    return Ok(());
}
