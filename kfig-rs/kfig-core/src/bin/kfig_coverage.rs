use std::fs;
use std::path::{Path, PathBuf};

use kfig_core::rust_export::{solve_render_export, FigureStatus};
use serde::Serialize;

fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/figures")
}

fn renders_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/rust-renders")
}

#[derive(Serialize)]
struct StatusFile {
    generated_at: String,
    solve_ok: usize,
    render_ok: usize,
    rows: Vec<FigureStatus>,
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let fast = args.iter().any(|a| a == "--fast");
    let only = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1).cloned());
    let index_path = corpus_root().join("index.json");
    let index: Vec<serde_json::Value> =
        serde_json::from_str(&fs::read_to_string(index_path).expect("index.json")).unwrap();
    let out_dir = renders_root();
    let _ = fs::create_dir_all(&out_dir);
    let mut rows = Vec::new();
    for ent in &index {
        let fid = ent["fid"].as_str().unwrap();
        if let Some(ref one) = only {
            if fid != one {
                continue;
            }
        } else if fast {
            let sample = [
                "2021-csat-가형-p3-q9-f0",
                "2021-june-가형-p11-q27-f12",
                "2022-csat-기하-p12-q29-f31",
            ];
            if !sample.iter().any(|s| fid.contains(s)) {
                continue;
            }
        }
        let spec = corpus_root().join(fid).join("spec.kfig");
        let text = fs::read_to_string(&spec).expect("spec");
        let py_png = corpus_root().join(fid).join("python.png");
        let (w, h) = if py_png.exists() {
            let im = image::open(&py_png).expect("python.png");
            (im.width(), im.height())
        } else {
            (800, 400)
        };
        let svg_out = out_dir.join(format!("{fid}.svg"));
        let png_out = out_dir.join(format!("{fid}.png"));
        let row = solve_render_export(
            fid,
            &text,
            &svg_out,
            &png_out,
            (w, h),
            Some(&py_png),
        );
        eprintln!(
            "{} solve={} {:?}ms res={:?}",
            fid, row.solve_ok, row.solve_ms, row.residual
        );
        rows.push(row);
    }
    let solve_ok = rows.iter().filter(|r| r.solve_ok).count();
    let render_ok = rows.iter().filter(|r| r.render_ok).count();
    let status = StatusFile {
        generated_at: chrono_lite_now(),
        solve_ok,
        render_ok,
        rows,
    };
    let status_path = out_dir.join("status.json");
    fs::write(
        status_path,
        serde_json::to_string_pretty(&status).unwrap(),
    )
    .unwrap();
    println!("solve {solve_ok}/{render_ok} rendered → {}", out_dir.display());
}

fn chrono_lite_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    format!("{:?}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs())
}