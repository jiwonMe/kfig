use std::fs;
use std::path::PathBuf;
use std::process;

use kfig_core::rust_export::{solve_render_export, FigureStatus};

fn corpus_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/figures")
}

fn renders_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/rust-renders")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let fid = args
        .iter()
        .position(|a| a == "--fid")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .or_else(|| args.get(1).cloned())
        .unwrap_or_else(|| {
            eprintln!("usage: kfig-coverage-one --fid <fid>");
            process::exit(2);
        });
    let spec = corpus_root().join(&fid).join("spec.kfig");
    let text = fs::read_to_string(&spec).unwrap_or_else(|e| {
        let st = FigureStatus {
            fid: fid.clone(),
            solve_ok: false,
            solve_ms: 0,
            render_ok: false,
            render_ms: 0,
            residual: None,
            iou_diag: None,
            chamfer_diag: None,
            error: Some(e.to_string()),
        };
        println!("{}", serde_json::to_string(&st).unwrap());
        process::exit(0);
    });
    let py_png = corpus_root().join(&fid).join("python.png");
    let (w, h) = if py_png.exists() {
        let im = image::open(&py_png).expect("python.png");
        (im.width(), im.height())
    } else {
        (800, 400)
    };
    let out_dir = renders_root();
    let svg_out = out_dir.join(format!("{fid}.svg"));
    let png_out = out_dir.join(format!("{fid}.png"));
  let row = solve_render_export(&fid, &text, &svg_out, &png_out, (w, h), Some(&py_png));
    println!("{}", serde_json::to_string(&row).unwrap());
}