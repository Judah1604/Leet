use anyhow::{Context, Result};
use inquire::{Confirm, Select, Text, required};
use serde::{Deserialize, Serialize};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub const LANGUAGE_CHOICES: &[&str] = &[
    "javascript",
    "rust",
    "python3",
    "cpp",
    "java",
    "golang",
    "c",
];
pub const EDITOR_CHOICES: &[&str] = &[
    "zed", "vscode", "cursor", "neovim", "vim", "sublime", "helix", "pycharm", "nano", "windsurf",
    "emacs",
];

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub directory: String,
    pub default_language: String,
    pub show_description: bool,
    pub open_in_editor: bool,
    pub default_editor: String,
    pub username: Option<String>,
}

/// `<config_dir>/lc/config.toml`, e.g. `%APPDATA%\lc\config.toml` on Windows.
pub fn config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir().context("Could not determine the config directory")?;
    Ok(dir.join("lc").join("config.toml"))
}

/// Loads the config and its raw text. Returns None if the file doesn't exist yet.
pub fn load_config(path: &Path) -> Result<Option<(Config, String)>> {
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(e).with_context(|| format!("Couldn't read {}", path.display()));
        }
    };
    let config =
        toml::from_str(&raw).with_context(|| format!("Couldn't parse {}", path.display()))?;
    Ok(Some((config, raw)))
}

pub fn write_config_text(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("Couldn't create {}", dir.display()))?;
    }
    std::fs::write(path, text).with_context(|| format!("Couldn't write {}", path.display()))
}

/// Asks for the initial settings and saves them to `path`.
pub fn first_run_setup(path: &Path) -> Result<Config> {
    println!("No config found, let's set one up.");
    println!("It will be saved to {}\n", path.display());

    let directory = Text::new("Where should problem files be saved?")
        .with_placeholder("eg: C:/Users/HP/Documents/GitHub/LeetCode")
        .with_validator(required!("Please enter a folder"))
        .prompt()?;
    let default_language = Select::new("Default language?", LANGUAGE_CHOICES.to_vec())
        .prompt()?
        .to_string();
    let username = Text::new("Leetcode Username?")
        .with_placeholder("eg: johndoe")
        .with_validator(required!("Please enter a valid username"))
        .prompt()?;
    let show_description = Confirm::new("Show description after fetching?")
        .with_default(true)
        .prompt()?;
    let open_in_editor = Confirm::new("Open file in editor?")
        .with_default(true)
        .prompt()?;
    let default_editor = Select::new("Default editor?", EDITOR_CHOICES.to_vec())
        .prompt()?
        .to_string();

    let config = Config {
        directory,
        default_language,
        show_description,
        open_in_editor,
        default_editor,
        username: Some(username),
    };
    write_config_text(path, &toml::to_string_pretty(&config)?)?;
    println!("Saved config to {}\n", path.display());
    Ok(config)
}
