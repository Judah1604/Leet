mod cache;
mod config;
mod fetch_daily;
mod fetch_editor;
mod fetch_lang;
mod fetch_problem;
mod fetch_random;
mod fetch_stats;
mod manage_problems;
mod open_editor;
mod open_problem;
mod write_problem;

use crate::{
    config::EDITOR_CHOICES,
    fetch_daily::fetch_daily,
    fetch_problem::fetch_problem,
    fetch_random::fetch_random,
    fetch_stats::fetch_stats,
    manage_problems::{
        delete_problem, list_problems, load_problems, mark_attempted, mark_solved, mark_unsolved,
        sync_problems,
    },
    open_editor::open_in_editor,
    open_problem::open_problem,
};
use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};
use fetch_editor::find_editor;
use fetch_lang::find_lang;
use inquire::{Confirm, CustomType, Select, Text, required};
use toml_edit::{DocumentMut, value};

#[derive(Debug, Clone, ValueEnum)]
enum Open {
    Editor,
    Browser,
}

#[derive(Debug, Clone, ValueEnum)]
enum ListType {
    Unsolved,
    Solved,
    Attempted,
}

#[derive(Debug, Clone, ValueEnum)]
enum ConfigAction {
    Show,
    Edit,
    Open,
}

#[derive(Debug, Clone, ValueEnum)]
enum Difficulty {
    All,
    Easy,
    Medium,
    Hard,
}

#[derive(Parser, Debug)]
#[command(
    name = "lc",
    version,
    about = "Your local LeetCode workspace companion."
)]
struct Args {
    code: Option<u64>,
    #[arg(short, long)]
    lang: Option<String>,
    #[arg(long)]
    update: bool,
    #[arg(long)]
    stats: bool,
    #[arg(long)]
    sync: bool,
    #[arg(long)]
    solved: Option<u64>,
    #[arg(long)]
    unsolve: Option<u64>,
    #[arg(long)]
    open_profile: bool,
    #[arg(long)]
    daily: bool,
    #[arg(long)]
    delete: Option<u64>,
    #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "attempted")]
    list: Option<ListType>,
    #[arg(long, value_enum, requires = "code")]
    open: Option<Open>,
    #[arg(long, value_enum, num_args = 0..=1, default_missing_value = "all")]
    random: Option<Difficulty>,
    #[arg(
        long,
        value_enum,
        num_args = 0..=1,
        default_missing_value = "show"
    )]
    config: Option<ConfigAction>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.update && args.code.is_none() {
        let problems = cache::refresh_cache()?;
        println!("Cached {} problems.", problems.len());
        return Ok(());
    }

    // Config processing
    let config_path = config::config_path()?;
    let loaded = config::load_config(&config_path)?;

    // Handle Show before consuming loaded
    if matches!(&args.config, Some(ConfigAction::Show)) {
        println!("Config file: {}", config_path.display());

        match &loaded {
            Some((config, _)) => {
                println!("\n{}", toml::to_string_pretty(config)?);
            }
            None => {
                println!("\nNo config yet. Run `lc` to set one up.");
            }
        }

        return Ok(());
    }

    let (config, raw_text, first_run) = match loaded {
        Some((config, raw)) => (config, raw, false),
        None => {
            let config = config::first_run_setup(&config_path)?;
            let raw = toml::to_string_pretty(&config)?;
            (config, raw, true)
        }
    };

    let mut doc = raw_text
        .parse::<DocumentMut>()
        .with_context(|| format!("Couldn't parse {}", config_path.display()))?;

    if let Some(action) = args.config {
        match action {
            ConfigAction::Show => unreachable!(),

            ConfigAction::Edit => {
                let dir_slug = Text::new("New Directory?")
                    .with_placeholder("eg: C:/Users/HP/Documents/GitHub/LeetCode")
                    .with_help_message("Press Enter to submit")
                    .prompt()?;

                let lang_slug = match args.lang {
                    Some(l) => l,
                    None => Select::new("Language?", config::LANGUAGE_CHOICES.to_vec())
                        .prompt()?
                        .to_string(),
                };

                let descrip_slug = Confirm::new("Show description after fetching?")
                    .with_default(true)
                    .prompt()?;

                let default_editor = Select::new("Default editor?", EDITOR_CHOICES.to_vec())
                    .prompt()?
                    .to_string();

                let open_editor_bool = Confirm::new("Open files in editor?")
                    .with_default(true)
                    .prompt()?;

                let username = Text::new("Leetcode Username?")
                    .with_placeholder("eg: johndoe")
                    .with_validator(required!("Please enter a valid username"))
                    .prompt()?;

                doc["directory"] = value(dir_slug);
                doc["show_description"] = value(descrip_slug);
                doc["default_language"] = value(lang_slug);
                doc["default_editor"] = value(default_editor);
                doc["open_in_editor"] = value(open_editor_bool);
                doc["username"] = value(username);

                config::write_config_text(&config_path, &doc.to_string())?;

                println!("Your new configuration has been saved successfully.");
            }

            ConfigAction::Open => {
                let Some(editor) = find_editor(&config.default_editor) else {
                    anyhow::bail!("Unsupported editor: {}", config.default_editor);
                };

                let reuse_editor_prompt = Confirm::new("Reuse existing editor window?")
                    .with_default(true)
                    .prompt()?;

                open_in_editor(&config_path, editor, reuse_editor_prompt);
            }
        }

        return Ok(());
    }
    // List problems
    if let Some(list_type) = args.list {
        let (path, _) = load_problems(&config)?;
        println!("Problems path: {}", path.display());

        match list_type {
            ListType::Unsolved => {
                list_problems(&config, "unsolved".to_string())?;
            }
            ListType::Solved => {
                list_problems(&config, "solved".to_string())?;
            }
            ListType::Attempted => {
                list_problems(&config, "attempted".to_string())?;
            }
        }
        return Ok(());
    }

    if args.open_profile {
        let Some(username) = &config.username else {
            anyhow::bail!("No username configured.");
        };

        open::that(format!("https://leetcode.com/u/{username}/"))?;
        return Ok(());
    }

    if args.daily {
        fetch_daily(&config)?;
        return Ok(());
    }

    // Open problem
    if let Some(open_type) = args.open
        && let Some(code) = args.code
    {
        match open_type {
            Open::Editor => {
                open_problem(code, "editor".to_string(), &config)?;
            }
            Open::Browser => {
                open_problem(code, "browser".to_string(), &config)?;
            }
        }
        return Ok(());
    }

    // Fetch random
    if let Some(difficulty) = args.random {
        println!("Fetching random problem...");

        match difficulty {
            Difficulty::All => {
                fetch_random("all".to_string(), &config)?;
            }
            Difficulty::Easy => {
                fetch_random("Easy".to_string(), &config)?;
            }
            Difficulty::Medium => {
                fetch_random("Medium".to_string(), &config)?;
            }
            Difficulty::Hard => {
                fetch_random("Hard".to_string(), &config)?;
            }
        }
        return Ok(());
    }

    // Sync
    if args.sync {
        match sync_problems(&config) {
            Ok(_) => {}
            Err(e) => {
                println!("Error encountered in syncing problems! {}", e)
            }
        }

        return Ok(());
    }

    // Mark solved
    if let Some(id) = args.solved {
        mark_solved(id, &config)?;
        println!("Problem {id} marked as solved!");
        return Ok(());
    }
    // Mark unsolved
    if let Some(id) = args.unsolve {
        mark_unsolved(id, &config)?;
        return Ok(());
    }

    // Delete by id
    if let Some(id) = args.delete {
        let confirm_delete = Confirm::new("Are you sure you want to delete this problem?")
            .with_default(true)
            .prompt()?;

        if confirm_delete {
            delete_problem(id, &config)?;
        } else {
            println!("Problem {id} wasnt deleted.")
        }

        return Ok(());
    }

    // Stats processing
    if args.stats {
        let username = match config.username {
            Some(u) => u,
            None => Text::new("Leetcode Username?")
                .with_placeholder("eg: johndoe")
                .with_validator(required!("Please enter a valid username"))
                .prompt()?,
        };

        if !doc.contains_key("username") {
            doc["username"] = value(&username);
            config::write_config_text(&config_path, &doc.to_string())?;
        }

        match fetch_stats(username) {
            Ok(_) => {}
            Err(e) => {
                println!("Error encountered in fetching stats: {e}")
            }
        }

        return Ok(());
    }

    // Code processing
    let code = match args.code {
        Some(c) => c,
        None => CustomType::<u64>::new("Problem number?")
            .with_error_message("Please enter a number")
            .prompt()?,
    };

    let config_slug = first_run
        || Confirm::new("Use previous configuration?")
            .with_default(true)
            .prompt()?;

    mark_attempted(code, &config)?;

    if config_slug {
        let Some(lang) = find_lang(&config.default_language) else {
            anyhow::bail!("Unsupported language: {0}", config.default_language);
        };
        let Some(editor) = find_editor(&config.default_editor) else {
            anyhow::bail!("Unsupported editor: {0}", config.default_editor);
        };

        let reuse_editor_prompt = Confirm::new("Reuse existing editor window?")
            .with_default(true)
            .prompt()?;

        match fetch_problem(
            code,
            &lang,
            config.open_in_editor,
            config.show_description,
            config.directory,
            args.update,
            editor,
            reuse_editor_prompt,
        ) {
            Ok(d) => d,
            Err(e) => {
                println!("Error occurred in fetching problem: {e:#}");
                return Ok(());
            }
        };
    } else {
        let dir_slug = Text::new("New Directory?")
            .with_placeholder("eg: C:/Users/HP/Documents/GitHub/LeetCode")
            .with_help_message("Press Enter to submit")
            .prompt()?;

        let lang_slug = match args.lang {
            Some(l) => l,
            None => Select::new("Language?", config::LANGUAGE_CHOICES.to_vec())
                .prompt()?
                .to_string(),
        };

        let Some(lang) = find_lang(&lang_slug) else {
            anyhow::bail!("Unsupported language: {lang_slug}");
        };

        let Some(editor) = find_editor(&config.default_editor) else {
            anyhow::bail!("Unsupported editor: {0}", config.default_editor);
        };

        let descrip_slug = Confirm::new("Show description after fetching?")
            .with_default(true)
            .prompt()?;

        let open_editor_bool = Confirm::new("Open file in editor?")
            .with_default(true)
            .prompt()?;

        let mut reuse_editor_window = false;

        if open_editor_bool {
            let reuse_editor_prompt = Confirm::new("Reuse existing editor window?")
                .with_default(true)
                .prompt()?;

            reuse_editor_window = reuse_editor_prompt;
        }

        match fetch_problem(
            code,
            &lang,
            open_editor_bool,
            descrip_slug,
            dir_slug,
            args.update,
            editor,
            reuse_editor_window,
        ) {
            Ok(d) => d,
            Err(e) => {
                println!("Error occurred in fetching problem: {e:#}");
                return Ok(());
            }
        }

        doc["show_description"] = value(descrip_slug);
        doc["default_language"] = value(lang_slug);
        doc["open_in_editor"] = value(open_editor_bool);

        config::write_config_text(&config_path, &doc.to_string())?;
    }

    Ok(())
}
