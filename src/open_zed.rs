use std::process::Command;

pub fn open_in_zed(path: &std::path::Path) {
    match Command::new("zed").arg(path).spawn() {
        Ok(_) => {}
        Err(e) => println!("Couldn't open Zed ({e}). Is `zed` on your PATH?"),
    }
}
