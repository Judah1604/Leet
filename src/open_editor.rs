use crate::fetch_editor::Editor;
use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn open_in_editor(path: &std::path::Path, editor: &Editor, reuse_editor_window: bool) {
    let editor_name = capitalize(editor.slug);
    println!("Opening in {}... ", editor_name);

    thread::sleep(Duration::from_secs(2));

    let args = {
        if reuse_editor_window {
            editor.reuse
        } else {
            editor.new
        }
    };

    match Command::new(&editor.command).args(args).arg(path).spawn() {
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
