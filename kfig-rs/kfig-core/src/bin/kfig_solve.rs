use std::env;
use std::path::Path;

use kfig_core::build;

fn main() {
    let path = env::args().nth(1).unwrap_or_else(|| "specs/2022-sept-12-55.kfig".into());
    let text = std::fs::read_to_string(Path::new(&path)).expect("read spec");
    let panels = match build(&text) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("compile: {}", e.format());
            std::process::exit(1);
        }
    };
    for p in panels {
        let mut panel = p.borrow_mut();
        if let Err(e) = panel.solve(30, 0) {
            eprintln!("solve: {}", e.format());
            std::process::exit(1);
        }
    }
    println!("ok: {}", path);
}