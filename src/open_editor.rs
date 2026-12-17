use crate::fetch_editor::Editor;
use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn open_in_editor(path: &std::path::Path, editor: &Editor) {
    let editor_name = capitalize(editor.slug);
    println!("Opening in {}... ", editor_name);

    thread::sleep(Duration::from_secs(2));

    match Command::new(&editor.command)
        .args(editor.args)
        .arg(path)
        .spawn()
    {
        Ok(_) => {}
        Err(e) => println!(
            "Couldn't open {editor_name} ({e}). Is `{}` on your PATH?",
            editor.command
        ),
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();

    match chars.next() {
        Some(c) => c.to_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}
