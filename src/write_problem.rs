use std::path::PathBuf;
use crate::open_zed::open_in_zed;

pub fn write_problem(
    id: u64,
    slug: &str,
    title: &str,
    difficulty: &str,
    description: &str,
    snippet: &str,
    ext: &str,
    comment: &str,
    openzed_bool: bool,
) -> std::io::Result<()> {
    let dir = PathBuf::from("C:/Users/HP/Documents/GitHub/LeetCode");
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

    if openzed_bool {
        open_in_zed(&path);
    }

    Ok(())
}

fn as_comment(text: &str, prefix: &str) -> String {
    text.lines()
        .map(|l| format!("{prefix} {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}
