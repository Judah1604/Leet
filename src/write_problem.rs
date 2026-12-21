use crate::{fetch_editor::Editor, open_editor::open_in_editor};
use std::path::PathBuf;

pub fn write_problem(
    id: u64,
    slug: &str,
    title: &str,
    difficulty: &str,
    description: &str,
    snippet: &str,
    ext: &str,
    comment: &str,
    open_editor_bool: bool,
    editor: &Editor,
    folder_path: &str,
    reuse_editor_window: bool,
) -> std::io::Result<()> {
    let dir = PathBuf::from(folder_path);
    std::fs::create_dir_all(&dir)?;

    let path = dir.join(format!("{id:04}-{slug}.{ext}"));

    if path.exists() {
        println!("{} already exists, not overwriting", path.display());
        return Ok(());
    }

    let contents = format!(
        "{comment} {id}. {title} [{difficulty}]\n{comment} https://leetcode.com/problems/{slug}/\n{comment}\n{}\n\n{snippet}\n",
        as_comment(description, comment)
    );
    println!("Writing file at {}", path.display());
    std::fs::write(&path, contents)?;

    if open_editor_bool {
        open_in_editor(&path, &editor, reuse_editor_window);
    }

    Ok(())
}

fn as_comment(text: &str, prefix: &str) -> String {
    text.lines()
        .map(|l| format!("{prefix} {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}
