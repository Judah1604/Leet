use std::process::Command;
use std::thread;
use std::time::Duration;

pub fn open_in_zed(path: &std::path::Path) {
    println!("Opening in Zed... ");

    thread::sleep(Duration::from_secs(2));

    match Command::new("zed").arg("--existing").arg(path).spawn() {
        Ok(_) => {}
        Err(e) => println!("Couldn't open Zed ({e}). Is `zed` on your PATH?"),
    }
}
