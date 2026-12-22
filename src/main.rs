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
    config::EDITOR_CHOICES, fetch_daily::fetch_daily, fetch_problem::fetch_problem, fetch_random::fetch_random, fetch_stats::fetch_stats, manage_problems::{
        delete_problem, list_problems, load_problems, mark_attempted, mark_solved, mark_unsolved, search_problems, sync_problems,
    }, open_editor::open_in_editor, open_problem::open_problem,
};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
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

#[derive(Debug, Clone, Subcommand)]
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
    about = "Your local LeetCode workspace companion.",
    args_conflicts_with_subcommands = true
)]
struct Args {
    /// Problem number to fetch (asked for if omitted)
    code: Option<u64>,

    /// Language to use (overrides your default)
    #[arg(long)]
    lang: Option<String>,

    /// Refresh the problem cache before fetching
    #[arg(long)]
    update: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Show your LeetCode stats (needs a username in the config)
    Stats,
    /// List problems from your local progress log
    List {
        #[arg(value_enum, default_value = "attempted")]
        list_type: ListType,
    },
    /// Sync the progress log with the files in your workspace
    Sync,
    /// Refresh the local problem cache
    Update,
    /// Fetch today's daily challenge
    Daily,
    /// Open your LeetCode profile in the browser
    Profile,
    /// Open a problem in the browser or your editor
    Open {
        id: u64,

        #[arg(value_enum)]
        target: Open,
    },
    /// Delete a problem's file and its tracking entry
    Delete {
        id: u64,
    },
    /// Mark a problem as solved
    Solved {
        id: u64,
    },
    /// Remove a problem's solved status
    Unsolve {
        id: u64,
    },
    /// Pick a random unattempted problem
    Random {
        #[arg(value_enum, default_value = "all")]
        difficulty: Difficulty,
    },
    /// Show or edit the configuration
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Search the cached problem list
    Search {
        query: String,
    
        #[arg(short, long, value_enum, default_value = "all")]
        difficulty: Difficulty,
    
        #[arg(short, long, default_value_t = 20)]
        limit: usize,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();

    if matches!(&args.command, Some(Commands::Update)) || (args.update && args.code.is_none()) {
        let problems = cache::refresh_cache()?;
        println!("Cached {} problems.", problems.len());
        return Ok(());
    }

    // Config processing
    let config_path = config::config_path()?;
    let loaded = config::load_config(&config_path)?;

    // Handle Show before consuming loaded
    if matches!(
        &args.command,
        Some(Commands::Config {
            action: ConfigAction::Show
        })
    ) {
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

    match args.command {
        Some(Commands::Config { action }) => {
            match action {
                ConfigAction::Show => unreachable!(),
                ConfigAction::Edit => {
                    let dir_slug = Text::new("New Directory?")
                        .with_placeholder("eg: C:/Users/HP/Documents/GitHub/LeetCode")
                        .with_help_message("Press Enter to submit")
                        .prompt()?;
                    let lang_slug = match &args.lang {
                        Some(lang) => lang.clone(),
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
        Some(Commands::List { list_type }) => {
            let (path, _) = load_problems(&config)?;
            println!("Problems path: {}", path.display());
            match list_type {
                ListType::Unsolved => list_problems(&config, "unsolved".to_string())?,
                ListType::Solved => list_problems(&config, "solved".to_string())?,
                ListType::Attempted => list_problems(&config, "attempted".to_string())?,
            }
            return Ok(());
        }
        Some(Commands::Profile) => {
            let Some(username) = &config.username else {
                anyhow::bail!("No username configured.");
            };
            open::that(format!("https://leetcode.com/u/{username}/"))?;
            return Ok(());
        }
        Some(Commands::Daily) => {
            fetch_daily(&config)?;
            return Ok(());
        }
        Some(Commands::Open { id, target }) => {
            match target {
                Open::Editor => open_problem(id, "editor".to_string(), &config)?,
                Open::Browser => open_problem(id, "browser".to_string(), &config)?,
            }
            return Ok(());
        }
        Some(Commands::Random { difficulty }) => {
            println!("Fetching random problem...");
            match difficulty {
                Difficulty::All => fetch_random("all".to_string(), &config)?,
                Difficulty::Easy => fetch_random("Easy".to_string(), &config)?,
                Difficulty::Medium => fetch_random("Medium".to_string(), &config)?,
                Difficulty::Hard => fetch_random("Hard".to_string(), &config)?,
            }
            return Ok(());
        }
        Some(Commands::Sync) => {
            match sync_problems(&config) {
                Ok(_) => {}
                Err(e) => println!("Error encountered in syncing problems! {}", e),
            }
            return Ok(());
        }
        Some(Commands::Solved { id }) => {
            mark_solved(id, &config)?;
            println!("Problem {id} marked as solved!");
            return Ok(());
        }
        Some(Commands::Unsolve { id }) => {
            mark_unsolved(id, &config)?;
            return Ok(());
        }
        Some(Commands::Delete { id }) => {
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
        Some(Commands::Search { query, difficulty, limit }) => {
            println!("Searching problems for {}...", query);

            let difficulty_text: String;
            match difficulty {
                Difficulty::All => difficulty_text = "all".to_string(),
                Difficulty::Easy => difficulty_text = "Easy".to_string(),
                Difficulty::Medium => difficulty_text = "Medium".to_string(),
                Difficulty::Hard => difficulty_text = "Hard".to_string(),
            }

            search_problems(query, difficulty_text, limit, &config)?;
            
            return Ok(());
        }
        Some(Commands::Stats) => {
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
                Err(e) => println!("Error encountered in fetching stats: {e}"),
            }
            return Ok(());
        }
        Some(Commands::Update) => unreachable!(),
        None => {}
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
        let lang_slug = args.lang.as_deref().unwrap_or(&config.default_language);
        let Some(lang) = find_lang(lang_slug) else {
            anyhow::bail!("Unsupported language: {lang_slug}");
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

        let lang_slug = match &args.lang {
            Some(l) => l.clone(),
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
