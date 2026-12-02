use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use image::ImageEncoder;
use kfig_core::build;
use kfig_core::coverage_metric::{
    chamfer_stroke, load_gray_png, rasterize_png, rgba_from_raw, stroke_iou, visual_pass,
};
use kfig_core::render_source;
use serde::Serialize;

#[derive(Serialize)]
struct Row {
    fid: String,
    parse_ok: bool,
    solve_ok: bool,
    render_ok: bool,
    residual: Option<f64>,
    solve_ms: u64,
    render_ms: u64,
    iou: Option<f64>,
    chamfer: Option<f64>,
    visual_pass: bool,
    error: Option<String>,
}

fn corpus_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/figures")
}

fn run_one(fid: &str, write_sheet: bool) -> Row {
    let dir = corpus_root().join(fid);
    let spec = dir.join("spec.kfig");
    let py_png = dir.join("python.png");
    let mut row = Row {
        fid: fid.into(),
        parse_ok: false,
        solve_ok: false,
        render_ok: false,
        residual: None,
        solve_ms: 0,
        render_ms: 0,
        iou: None,
        chamfer: None,
        visual_pass: false,
        error: None,
    };
    let text = match fs::read_to_string(&spec) {
        Ok(t) => t,
        Err(e) => {
            row.error = Some(e.to_string());
            return row;
        }
    };
    row.parse_ok = true;
    let t0 = Instant::now();
    let panels = match build(&text) {
        Ok(p) => p,
        Err(e) => {
            row.error = Some(e.format());
            return row;
        }
    };
    for p in &panels {
        let mut panel = p.borrow_mut();
        if let Err(e) = panel.solve(30, 0) {
            row.solve_ms = t0.elapsed().as_millis() as u64;
            row.error = Some(e.format());
            return row;
        }
    }
    row.solve_ok = true;
    row.solve_ms = t0.elapsed().as_millis() as u64;
  let t1 = Instant::now();
    let svg = match render_source(&text, 0) {
        Ok(s) => s,
        Err(e) => {
            row.error = Some(e.format());
            return row;
        }
    };
    row.render_ok = true;
    row.render_ms = t1.elapsed().as_millis() as u64;
    if !py_png.exists() {
        return row;
    }
    let ref_gray = match load_gray_png(&py_png) {
        Ok(g) => g,
        Err(e) => {
            row.error = Some(e);
            return row;
        }
    };
    let w = ref_gray.width().max(480);
    let h = ref_gray.height().max(360);
    let raw = match rasterize_png(&svg, w, h) {
        Ok(r) => r,
        Err(e) => {
            row.error = Some(e);
            return row;
        }
    };
    let rust = image::DynamicImage::ImageRgba8(rgba_from_raw(&raw, w, h)).to_luma8();
    let iou = stroke_iou(&ref_gray, &rust);
    let ch = chamfer_stroke(&ref_gray, &rust);
    row.iou = Some(iou);
    row.chamfer = Some(ch);
    row.visual_pass = visual_pass(iou, ch);
    if write_sheet && iou < 0.85 {
        write_sheet_png(fid, &ref_gray, &rust, iou);
    }
    row
}

fn write_sheet_png(fid: &str, left: &image::GrayImage, right: &image::GrayImage, iou: f64) {
    let out_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sheets/rust");
    let _ = fs::create_dir_all(&out_dir);
    let w = left.width() + right.width() + 12;
    let h = left.height().max(right.height()) + 28;
    let mut sheet = image::RgbaImage::new(w, h);
    sheet.fill(255);
    image::imageops::overlay(
        &mut sheet,
        &image::DynamicImage::ImageLuma8(left.clone()).to_rgba8(),
        0,
        24,
    );
    image::imageops::overlay(
        &mut sheet,
        &image::DynamicImage::ImageLuma8(right.clone()).to_rgba8(),
        (left.width() + 12) as i64,
        24,
    );
    let path = out_dir.join(format!("{fid}_iou{iou:.2}.png"));
    let _ = fs::File::create(&path).and_then(|mut f| {
        let enc = image::codecs::png::PngEncoder::new(&mut f);
        enc.write_image(sheet.as_raw(), w, h, image::ColorType::Rgba8.into())
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
    });
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let fast = args.iter().any(|a| a == "--fast");
    let sheets = !args.iter().any(|a| a == "--no-sheets");
    let only = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1).cloned());
    let index_path = corpus_root().join("index.json");
    let index: Vec<serde_json::Value> =
        serde_json::from_str(&fs::read_to_string(index_path).expect("index.json")).unwrap();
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
        rows.push(run_one(fid, sheets));
        eprintln!("{} {:?}", fid, rows.last().unwrap().visual_pass);
    }
    let pass = rows
        .iter()
        .filter(|r| r.parse_ok && r.solve_ok && r.render_ok && r.visual_pass)
        .count();
    let out = serde_json::json!({
        "total": rows.len(),
        "pass_visual": pass,
        "rows": rows,
    });
    let out_path = corpus_root().parent().unwrap().join("coverage-rust.json");
    fs::write(&out_path, serde_json::to_string_pretty(&out).unwrap()).unwrap();
    println!("{pass}/{} visual pass → {}", rows.len(), out_path.display());
}