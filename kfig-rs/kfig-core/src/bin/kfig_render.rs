use std::env;
use std::fs;
use std::path::Path;

use kfig_core::render::render_source;

fn main() {
    let path = env::args().nth(1).expect("usage: kfig-render spec.kfig [-o out.svg]");
    let out = env::args().nth(3).unwrap_or_else(|| {
        Path::new(&path)
            .file_stem()
            .unwrap()
            .to_str()
            .unwrap()
            .to_string()
            + ".svg"
    });
    let text = fs::read_to_string(&path).expect("read spec");
    let svg = render_source(&text, 0).expect("render failed");
    fs::write(&out, svg).expect("write svg");
    println!("ok -> {out}");
}