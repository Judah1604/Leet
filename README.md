# Leet


Leet helps developers set up their local workspace for LeetCode problems instantly. It fetches problem details, formats the description into readable text, and generates a starter file with the correct boilerplate code for your chosen language. Instead of manually copying HTML descriptions or searching for code snippets on the website, this tool handles the setup so you can start coding immediately.

## Installation

Clone the repository to your local machine:

```bash
git clone https://github.com/Judah1604/Leet.git
```

Navigate into the project directory and build the binary using Cargo:

```bash
cd Leet
cargo build --release
```

The compiled binary will be available at `target/release/lc`. You can move it to a directory in your system PATH for global access, or run it directly from the target directory.

## Configuration

Leet stores your default preferences in a `config.toml` file in your OS config directory, so `lc` works from any folder:

- Windows: `%APPDATA%\lc\config.toml`
- macOS: `~/Library/Application Support/lc/config.toml`
- Linux: `~/.config/lc/config.toml`

You don't need to create it by hand. The first time you run `lc`, it asks for your problems folder, default language, display options, preferred editor, and LeetCode username, then saves them there. Run `lc --config` to see the file's location and current settings.

Example `config.toml`:

```toml
directory = "C:/Users/HP/Documents/GitHub/LeetCode"
default_language = "javascript"
show_description = false
open_in_editor = true
default_editor = "zed"
username = "johndoe"
```

- **directory**: The path where problem files will be saved.
- **default_language**: The programming language used when skipping interactive prompts.
- **show_description**: Whether to print the problem description to the terminal after fetching.
- **open_in_editor**: Whether to automatically open the generated file in your chosen editor.
- **default_editor**: The editor to use when opening files (e.g., zed, vscode, neovim).
- **username**: Your LeetCode username, used for fetching stats.

## Usage

Run the `lc` command followed by a LeetCode problem number. The tool will prompt you to select a programming language and configure output options through an interactive interface.

```bash
./target/release/lc 1
```

If you prefer to specify arguments directly via the command line, you can use flags to skip the interactive prompts:

```bash
./target/release/lc 1 --lang rust
```

### Flags

| Flag | Description |
| :--- | :--- |
| `--lang <LANG>` | Language to use when not reusing the previous configuration. |
| `--config` | Print the current configuration and exit. |
| `--update` | Refresh the local problem list cache. On its own (`lc --update`) it refreshes, prints how many problems were cached, and exits. With a problem number (`lc 1 --update`) it refreshes before looking the problem up. |
| `--stats` | Fetch and display LeetCode submission statistics for the configured username. |
| `--sync` | Scan your workspace directory and update the local `problems.toml` log with all found problem IDs. |
| `--list` | List all problems in your workspace directory with their status (solved/attempted). |
| `--solved <ID>` | Manually mark a specific problem ID as solved in the local log. |
| `--delete <ID>` | Delete a problem file and remove it from the local log. |

When running without flags, the CLI guides you through:
1. Entering the problem number.
2. Confirming if you want to use the previous configuration from `config.toml` (on first run, setting it up instead).
3. Selecting a language if not using defaults.
4. Choosing whether to show the description in the terminal.
5. Deciding whether to open the file in your configured editor.

The tool performs the following actions:
1. Looks up the problem number in the local cache (see [Caching](#caching)), then queries the LeetCode GraphQL API for the problem metadata.
2. Converts the HTML problem description into plain text.
3. Creates a new file in your configured directory with the problem title, difficulty, description, and language-specific boilerplate code.
4. Optionally opens the new file in your configured code editor if enabled.

## Caching

LeetCode's API looks problems up by slug (e.g. `two-sum`), not by number. To translate a number into a slug without paging through the whole problem list every time, Leet keeps a local copy of the list (id, slug, and title for every problem).

- **Location**: `problems.json` inside an `lc` folder in your OS cache directory:
  - Windows: `%LOCALAPPDATA%\lc\problems.json`
  - macOS: `~/Library/Caches/lc/problems.json`
  - Linux: `~/.cache/lc/problems.json`
- **First run**: The full list is downloaded once (a few thousand problems, fetched 100 at a time) and saved.
- **Afterwards**: Lookups are read from the cache, so only the problem itself is fetched from LeetCode.
- **New problems**: If a number is higher than any cached problem, Leet assumes it's newly released and refreshes the list automatically. To avoid repeated downloads on typos, this auto-refresh is skipped if the cache was updated within the last hour, and numbers at or below the highest cached one never trigger it. Use `--update` to force a refresh.
- **Manual refresh**: Run `lc --update` at any time. A missing or corrupt cache file is simply rebuilt, so deleting it is always safe.

## Progress Tracking

Leet includes a lightweight progress tracking system that maintains a local log of your attempted and solved problems. This data is stored in a `problems.toml` file within your configured problems directory.

### Syncing Workspace

The `--sync` flag scans your entire problems directory and updates the local log to match the files currently on your disk. This is useful if you've manually created files or switched machines.

```bash
lc --sync
```

### Listing Problems

The `--list` flag displays all problems found in your workspace directory, marking them with a checkmark (✓) if they are recorded as solved, or a circle (○) if they are only attempted.

```bash
lc --list
```

### Marking Problems as Solved

You can manually mark a problem as solved using the `--solved` flag followed by the problem ID. This updates the local log without needing to interact with the LeetCode API.

```bash
lc --solved 1
```

### Deleting Problems

You can delete a problem file and remove it from your tracking log using the `--delete` flag followed by the problem ID. You will be asked to confirm the deletion.

```bash
lc --delete 1
```

## Features

- **Automatic Boilerplate Generation**: Fetches the initial code snippet for your selected language directly from LeetCode.
- **Readable Descriptions**: Converts HTML-formatted problem statements into clean, plain text for easier reading in your editor.
- **Multi-Language Support**: Supports JavaScript, TypeScript, Rust, Python, C++, Java, Go, and C.
- **Interactive CLI**: Uses intuitive prompts to guide you through language selection and configuration.
- **Editor Integration**: Automatically opens the generated file in your configured editor (Zed, VS Code, Neovim, Vim, Sublime, Helix, Windsurf, Emacs, or Cursor).
- **Overwrite Protection**: Checks for existing files to prevent overwriting previous work.
- **Local Problem Cache**: Stores the problem list locally so number lookups don't hit the network (see [Caching](#caching)).
- **Configurable Defaults**: Use `config.toml` to set your preferred directory, language, behavior, and editor.
- **User Stats**: Fetches and displays your LeetCode ranking and accepted submission counts by difficulty.
- **Progress Tracking**: Locally tracks attempted and solved problems via `problems.toml`, with commands to sync, list, update status, and delete entries.

## Technologies Used

| Technology | Description |
| :--- | :--- |
| [Rust](https://www.rust-lang.org/) | Systems programming language used for performance and safety. |
| [Clap](https://crates.io/crates/clap) | Command-line argument parser for handling user inputs. |
| [Reqwest](https://crates.io/crates/reqwest) | HTTP client for making API requests to LeetCode. |
| [Serde](https://crates.io/crates/serde) | Framework for serializing and deserializing JSON data. |
| [Inquire](https://crates.io/crates/inquire) | Library for building interactive terminal prompts. |
| [Html2Text](https://crates.io/crates/html2text) | Converts HTML content into readable plain text. |
| [Toml](https://crates.io/crates/toml) | Parses configuration files for default settings. |
| [num-format](https://crates.io/crates/num-format) | Formats numbers with locale-specific separators (e.g., commas for thousands). |

## Author Info

- X: [https://x.com/janusmakes](https://x.com/janusmakes)

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![CLI](https://img.shields.io/badge/CLI-Tool-brightgreen?style=for-the-badge)](https://en.wikipedia.org/wiki/Command-line_interface)

[![Readme was generated by Dokugen](https://img.shields.io/badge/Readme%20was%20generated%20by-Dokugen-brightgreen)](https://dokugen.samueltuoyo.com)