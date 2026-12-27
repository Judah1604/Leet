![Leet demo](demo.gif)

[![Listed in ToolIndex](https://toolindex.org/badges/leet.svg)](https://toolindex.org/tools/leet/)
[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![CLI](https://img.shields.io/badge/CLI-Tool-brightgreen?style=for-the-badge)](https://en.wikipedia.org/wiki/Command-line_interface)

# Leet

Your local LeetCode workspace companion.

Leet is a command-line tool built in Rust that brings LeetCode into your local development environment. Fetch problems, search by title, discover new challenges, generate language-specific starter files, track your progress, and open problems directly in your preferred editor.

Spend less time setting up and more time solving problems.

## Features

- **Automatic Boilerplate Generation:** Fetch language-specific starter code directly from LeetCode.
- **Daily Challenge:** Retrieve the current LeetCode daily challenge directly from the terminal.
- **Problem Search:** Search cached problems by title, with optional difficulty filtering and result limits.
- **Cross-Platform Release Builds:** Prebuilt executables for Windows, Linux, and macOS.
- **Random Problem Selection:** Discover new problems with optional difficulty filtering.
- **Attempted Problem Exclusion:** Random selection avoids problems you have already attempted locally.
- **Interactive Problem Preview:** Preview a random problem or daily challenge before deciding whether to solve it.
- **Rich Terminal Rendering:** Display formatted problem descriptions using Markdown rendering.
- **Multi-Language Support:** JavaScript, TypeScript, Rust, Python, C++, Java, Go, and C.
- **Editor Integration:** Open generated files directly in your preferred editor.
- **Multi-Language Solution Discovery:** Open existing solutions regardless of language, with interactive selection when multiple files exist.
- **Browser Integration:** Open problems and your LeetCode profile in your default browser.
- **Window Preferences:** Choose whether to reuse an existing editor window or open a new one.
- **Local Caching:** Cache problem metadata and descriptions for faster retrieval.
- **Automatic Cache Recovery:** Rebuild missing or incompatible cache files.
- **Progress Tracking:** Track, list, and manage attempted and solved problems locally.
- **User Statistics:** View your LeetCode ranking and accepted submission counts.
- **Overwrite Protection:** Prevent accidental overwriting of existing solutions.
- **Configurable Defaults:** View and edit persistent configuration directly in the terminal or open it in your preferred editor.

## Installation

### Prebuilt binaries (no Rust needed)

Download the appropriate executable from the [latest release](https://github.com/Judah1604/Leet/releases/latest).

| Platform | Download |
| :--- | :--- |
| Windows (x64) | [`lc.exe`](https://github.com/Judah1604/Leet/releases/latest/download/lc.exe) |
| Linux (x64) | [`lc-linux-x86_64`](https://github.com/Judah1604/Leet/releases/latest/download/lc-linux-x86_64) |
| macOS (Intel) | [`lc-macos-x86_64`](https://github.com/Judah1604/Leet/releases/latest/download/lc-macos-x86_64) |
| macOS (Apple Silicon) | [`lc-macos-aarch64`](https://github.com/Judah1604/Leet/releases/latest/download/lc-macos-aarch64) |

**Windows:** Place `lc.exe` in a directory on your PATH, then open a new terminal and run `lc 1`. The executable may be unsigned; verify that it came from the official repository before running it.

**Linux and macOS:** Rename the downloaded executable to `lc`, make it executable, and install it in a directory on your PATH. For example, on Linux x64:

```bash
mkdir -p ~/.local/bin
mv lc-linux-x86_64 ~/.local/bin/lc
chmod +x ~/.local/bin/lc
export PATH="$HOME/.local/bin:$PATH"
lc 1
```

On macOS, substitute the appropriate downloaded filename. Add the PATH export to your shell configuration to make it persistent if needed.

### With Cargo (any platform)

```bash
cargo install --git https://github.com/Judah1604/Leet
```

### From source

```bash
git clone https://github.com/Judah1604/Leet.git
cd Leet
cargo install --path .
```

## Quick Start

Fetch a problem by its LeetCode ID:

```bash
lc 1
```

Search for problems by title:

```bash
lc search "binary tree"
```

Discover a random problem:

```bash
lc random
```

Find a random problem of a specific difficulty:

```bash
lc random medium
```

Fetch the daily challenge:

```bash
lc daily
```

Open an existing solution:

```bash
lc open 224 editor
```

View your LeetCode statistics:

```bash
lc stats
```

List your solved problems:

```bash
lc list solved
```

## Configuration

Leet stores your preferences in a `config.toml` file inside your operating system's configuration directory.

| Platform | Location |
| :--- | :--- |
| Windows | `%APPDATA%\lc\config.toml` |
| macOS | `~/Library/Application Support/lc/config.toml` |
| Linux | `~/.config/lc/config.toml` |

The configuration file is automatically created through an interactive setup when you first run Leet.

Run the following command to view your current configuration and its location:

```bash
lc config show
```

Edit your configuration interactively in the terminal without requesting a problem ID:

```bash
lc config edit
```

Alternatively, open the configuration file in your preferred editor:

```bash
lc config open
```

### Example Configuration

```toml
directory = "C:/Users/HP/Documents/GitHub/LeetCode"
default_language = "javascript"
show_description = false
open_in_editor = true
default_editor = "zed"
username = "johndoe"
```

| Option | Description |
| :--- | :--- |
| `directory` | Directory where generated problem files are stored. |
| `default_language` | Preferred programming language. |
| `show_description` | Whether to display problem descriptions in the terminal. |
| `open_in_editor` | Whether to automatically open generated files. |
| `default_editor` | Preferred code editor. |
| `username` | LeetCode username used for retrieving statistics and opening your profile. |

## Usage

### Fetching Problems

Run `lc` followed by a LeetCode problem number:

```bash
lc 224
```

Leet retrieves the problem information, generates a starter file containing the description and language-specific boilerplate, and optionally opens it in your configured editor.

You can also specify a programming language:

```bash
lc 224 --lang rust
```

### Searching Problems

Search the local problem cache by title:

```bash
lc search string
lc search "binary tree"
```

Filter results by difficulty and limit the number of matches:

```bash
lc search string --difficulty easy --limit 30
lc search "binary tree" --difficulty medium
```

Search uses the local cache rather than making a separate API request for each query. Use `lc update` to refresh the cache.

Run `lc search --help` to view the available search options.

### Random Problems

Use the `random` subcommand to discover a problem:

```bash
lc random
```

Optionally, specify a difficulty:

```bash
lc random easy
lc random medium
lc random hard
```

Random problem selection:

1. Loads the local problem cache.
2. Excludes previously attempted problems.
3. Applies the requested difficulty filter.
4. Selects a random matching problem.
5. Displays its title and difficulty.
6. Optionally displays the formatted problem description.
7. Asks whether you would like to proceed.
8. Generates the starter file and optionally opens your editor.

This allows you to discover and preview problems without browsing the LeetCode website.

### Daily Challenge

Retrieve the current daily coding challenge:

```bash
lc daily
```

Preview the challenge and proceed through the same interactive workflow used for random problems.

### Opening Problems

Open a problem on LeetCode in your default browser:

```bash
lc open 224 browser
```

Open an existing local solution in your configured editor:

```bash
lc open 224 editor
```

Leet discovers solution files regardless of the configured default language. If multiple solutions exist for the same problem, an interactive menu lets you choose which file to open.

### Available Commands

| Command | Description |
| :--- | :--- |
| `lc <ID>` | Fetch a problem by ID. |
| `lc config show` | Display the current configuration. |
| `lc config edit` | Edit configuration interactively. |
| `lc config open` | Open configuration in your editor. |
| `lc daily` | Retrieve the daily challenge. |
| `lc open <ID> browser` | Open a problem in the browser. |
| `lc open <ID> editor` | Open an existing local solution. |
| `lc profile` | Open your LeetCode profile. |
| `lc update` | Refresh the local problem cache. |
| `lc stats` | Display LeetCode statistics. |
| `lc sync` | Synchronize progress with workspace files. |
| `lc list attempted` | List attempted problems. |
| `lc list unsolved` | List unsolved problems. |
| `lc list solved` | List solved problems. |
| `lc solved <ID>` | Mark a problem as solved. |
| `lc unsolve <ID>` | Remove a problem's solved status. |
| `lc delete <ID>` | Delete a problem and its tracking entry. |
| `lc search <QUERY>` | Search cached problems by title. |
| `lc random [DIFFICULTY]` | Select a random unattempted problem (defaults to all difficulties). |

### Available Flags

| Flag | Description |
| :--- | :--- |
| `--lang <LANG>` | Override the default language when fetching a problem. |
| `--update` | Refresh the cache before fetching a problem. |
| `--difficulty <DIFFICULTY>` | Filter search results by difficulty. |
| `--limit <NUMBER>` | Limit the number of search results. |
| `--help` | Display help for Leet or a subcommand. |
| `--version` | Display the installed version. |

```bash
lc --help
lc random --help
lc search --help
lc config --help
```

## Supported Languages

| Language | Identifier |
| :--- | :--- |
| JavaScript | `javascript` |
| TypeScript | `typescript` |
| Rust | `rust` |
| Python | `python` |
| C++ | `cpp` |
| Java | `java` |
| Go | `go` |
| C | `c` |

## Supported Editors

Leet integrates with the following editors:

- Zed
- Visual Studio Code
- Cursor
- Neovim
- Vim
- Sublime Text
- Helix
- Windsurf
- Emacs
- Nano
- PyCharm

Ensure your preferred editor's command-line executable is available in your system PATH.

Interactive workflows may also allow you to choose your window preference before opening a problem.

Window reuse behaviour depends on the capabilities of the selected editor.

## Caching

LeetCode's GraphQL API retrieves individual problems by their title slug rather than their frontend problem number.

Leet maintains a local problem cache to avoid repeatedly downloading the entire problem list.

The cache currently stores:

- Problem ID
- Title
- Title slug
- Difficulty
- Formatted problem description

Language-specific code snippets are retrieved separately from LeetCode when needed.

### Cache Location

The cache is stored in a `problems.json` file inside your operating system's cache directory.

| Platform | Location |
| :--- | :--- |
| Windows | `%LOCALAPPDATA%\lc\problems.json` |
| macOS | `~/Library/Caches/lc/problems.json` |
| Linux | `~/.cache/lc/problems.json` |

### Cache Behaviour

- **First Run:** Downloads the problem list and stores it locally.
- **Subsequent Runs:** Uses cached problem information for lookups, title searches, random selection, and difficulty filtering.
- **New Problems:** Automatically refreshes the cache when a requested problem ID exceeds the highest cached ID, subject to a refresh cooldown.
- **Automatic Recovery:** Missing, corrupted, or incompatible caches can be rebuilt automatically.
- **Manual Refresh:** Force a cache refresh whenever necessary.

```bash
lc update
```

You can also refresh the cache before fetching a specific problem:

```bash
lc 224 --update
```

The initial cache download may take some time because problem descriptions are included.

## Progress Tracking

Leet maintains a lightweight local progress log in a `problems.toml` file within your configured workspace directory.

This log tracks attempted and solved problem IDs independently of your LeetCode account.

### Synchronizing Your Workspace

Scan your workspace and synchronize the progress log with existing problem files:

```bash
lc sync
```

This is useful when importing existing solutions, manually creating files, or switching machines.

### Listing Problems

List attempted problems:

```bash
lc list attempted
```

List unsolved problems:

```bash
lc list unsolved
```

Problems with multiple solution files appear only once in the attempted list.

List solved problems:

```bash
lc list solved
```

### Marking Problems as Solved

Mark a problem as solved in your local progress log:

```bash
lc solved 224
```

### Removing Solved Status

Remove a problem's solved status without deleting its solution file:

```bash
lc unsolve 224
```

### Deleting Problems

Delete a problem file and remove its entry from the local progress log:

```bash
lc delete 224
```

Leet requests confirmation before deleting the file.

## User Statistics

Retrieve statistics for the LeetCode username specified in your configuration:

```bash
lc stats
```

Leet displays information including:

- Global ranking
- Total accepted problems
- Easy problems solved
- Medium problems solved
- Hard problems solved

Unlike local progress tracking, these statistics are retrieved directly from LeetCode.

Open your configured LeetCode profile in your default browser:

```bash
lc profile
```

## Technologies Used

| Technology | Purpose |
| :--- | :--- |
| [Rust](https://www.rust-lang.org/) | Core programming language. |
| [Clap](https://crates.io/crates/clap) | Command-line argument parsing and validation. |
| [Reqwest](https://crates.io/crates/reqwest) | HTTP requests to the LeetCode GraphQL API. |
| [Serde](https://crates.io/crates/serde) | Data serialization and deserialization. |
| [Serde JSON](https://crates.io/crates/serde_json) | JSON parsing and cache management. |
| [Inquire](https://crates.io/crates/inquire) | Interactive terminal prompts. |
| [Html2Text](https://crates.io/crates/html2text) | HTML-to-text conversion. |
| [Termimad](https://crates.io/crates/termimad) | Rich Markdown rendering in the terminal. |
| [Rand](https://crates.io/crates/rand) | Random problem selection. |
| [Anyhow](https://crates.io/crates/anyhow) | Error handling and propagation. |
| [TOML](https://crates.io/crates/toml) | Configuration and progress storage. |
| [open](https://crates.io/crates/open) | Open URLs in the default browser. |
| [toml_edit](https://crates.io/crates/toml_edit) | Edit TOML configuration. |
| [num-format](https://crates.io/crates/num-format) | Human-readable number formatting. |

## Author

Built by Judah.

- GitHub: [Judah1604](https://github.com/Judah1604)
- X: [@janusmakes](https://x.com/janusmakes)

---

Leet is an independent developer tool and is not officially affiliated with LeetCode.

