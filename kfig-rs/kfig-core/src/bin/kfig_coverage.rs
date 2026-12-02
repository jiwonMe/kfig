use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kfig_core::rust_export::FigureStatus;
use rayon::prelude::*;
use serde::Serialize;

fn corpus_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/figures")
}

fn renders_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/rust-renders")
}

fn worker_bin() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.join("kfig-coverage-one")))
        .filter(|p| p.exists())
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../target/release/kfig-coverage-one")
        })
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
    let no_gate = args.iter().any(|a| a == "--no-gate");
    let only = args.iter().position(|a| a == "--only").and_then(|i| args.get(i + 1).cloned());
    let timeout_secs = args
        .iter()
        .position(|a| a == "--timeout")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(220u64);
    let timeout = Duration::from_secs(timeout_secs);
    let jobs = args
        .iter()
        .position(|a| a == "--jobs")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4));
    let _ = rayon::ThreadPoolBuilder::new().num_threads(jobs).build_global();

    let index_path = corpus_root().join("index.json");
    let index: Vec<serde_json::Value> =
        serde_json::from_str(&fs::read_to_string(&index_path).expect("index.json")).unwrap();
    let mut fids: Vec<String> = index
        .iter()
        .filter_map(|ent| ent["fid"].as_str().map(String::from))
        .collect();
    if let Some(ref one) = only {
        fids.retain(|f| f == one);
    } else if fast {
        fids.retain(|f| {
            [
                "2021-csat-가형-p3-q9-f0",
                "2021-june-가형-p11-q27-f12",
                "2022-csat-기하-p12-q29-f31",
            ]
            .iter()
            .any(|s| f.contains(s))
        });
    }
    let out_dir = renders_root();
    let _ = fs::create_dir_all(&out_dir);
    let worker = worker_bin();
    if !worker.exists() {
        eprintln!("missing worker binary: {}", worker.display());
        std::process::exit(1);
    }

    let order: Arc<Vec<String>> = Arc::new(fids.clone());
    let map: Arc<Mutex<HashMap<String, FigureStatus>>> = Arc::new(Mutex::new(HashMap::new()));
    let status_path = out_dir.join("status.json");
    flush_status(&order, &map, &status_path);

    fids.par_iter().for_each(|fid| {
        let row = run_worker(&worker, fid, timeout);
        eprintln!(
            "{} solve={} {}ms render={} res={:?}",
            fid, row.solve_ok, row.solve_ms, row.render_ok, row.residual
        );
        {
            let mut g = map.lock().unwrap();
            g.insert(fid.clone(), row);
        }
        flush_status(&order, &map, &status_path);
    });

    if !no_gate && !fast {
        let gate =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/regression_gate.json");
        let retry = kfig_core::regression_gate::protected_regressions(&status_path, &gate);
        if !retry.is_empty() {
            eprintln!("retry {} protected figures (sequential)", retry.len());
            for fid in retry {
                let row = run_worker(&worker, &fid, timeout);
                eprintln!(
                    "retry {} solve={} render={} res={:?}",
                    fid, row.solve_ok, row.render_ok, row.residual
                );
                let mut g = map.lock().unwrap();
                g.insert(fid.clone(), row);
                drop(g);
                flush_status(&order, &map, &status_path);
            }
        }
    }

    let g = map.lock().unwrap();
    let solve_ok = g.values().filter(|r| r.solve_ok).count();
    let render_ok = g.values().filter(|r| r.render_ok).count();
    println!("solve {solve_ok}/{render_ok} rendered → {}", out_dir.display());
    if !no_gate && !fast {
        let gate =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/regression_gate.json");
        let (ok, regs) = kfig_core::regression_gate::check_at(&status_path, &gate);
        if !ok {
            eprintln!("regression gate FAILED:");
            for r in &regs {
                eprintln!("  {r}");
            }
            std::process::exit(2);
        }
        println!("regression gate OK");
    }
}

fn run_worker(bin: &Path, fid: &str, timeout: Duration) -> FigureStatus {
    let mut child = match Command::new(bin)
        .arg("--fid")
        .arg(fid)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return FigureStatus {
                fid: fid.into(),
                solve_ok: false,
                solve_ms: 0,
                render_ok: false,
                render_ms: 0,
                residual: None,
                iou_diag: None,
                chamfer_diag: None,
                error: Some(e.to_string()),
            };
        }
    };
    let mut stdout = child.stdout.take();
    let t0 = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut buf = String::new();
                if let Some(ref mut out) = stdout {
                    let _ = out.read_to_string(&mut buf);
                }
                if status.success() {
                    if let Ok(row) = serde_json::from_str::<FigureStatus>(buf.trim()) {
                        return row;
                    }
                }
                return FigureStatus {
                    fid: fid.into(),
                    solve_ok: false,
                    solve_ms: t0.elapsed().as_millis() as u64,
                    render_ok: false,
                    render_ms: 0,
                    residual: None,
                    iou_diag: None,
                    chamfer_diag: None,
                    error: Some(if buf.is_empty() {
                        format!("worker exit {:?}", status.code())
                    } else {
                        buf.lines().next().unwrap_or("worker failed").into()
                    }),
                };
            }
            Ok(None) => {
                if t0.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return FigureStatus {
                        fid: fid.into(),
                        solve_ok: false,
                        solve_ms: timeout.as_millis() as u64,
                        render_ok: false,
                        render_ms: 0,
                        residual: None,
                        iou_diag: None,
                        chamfer_diag: None,
                        error: Some("TIMEOUT".into()),
                    };
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                return FigureStatus {
                    fid: fid.into(),
                    solve_ok: false,
                    solve_ms: t0.elapsed().as_millis() as u64,
                    render_ok: false,
                    render_ms: 0,
                    residual: None,
                    iou_diag: None,
                    chamfer_diag: None,
                    error: Some(e.to_string()),
                };
            }
        }
    }
}

fn flush_status(order: &[String], map: &Mutex<HashMap<String, FigureStatus>>, path: &Path) {
    let g = map.lock().unwrap();
    let rows: Vec<FigureStatus> = order
        .iter()
        .filter_map(|fid| g.get(fid).cloned())
        .collect();
    let solve_ok = rows.iter().filter(|r| r.solve_ok).count();
    let render_ok = rows.iter().filter(|r| r.render_ok).count();
    let status = StatusFile {
        generated_at: epoch_now(),
        solve_ok,
        render_ok,
        rows,
    };
    let tmp = path.with_extension("json.tmp");
    if let Ok(body) = serde_json::to_string_pretty(&status) {
        let _ = fs::write(&tmp, body);
        let _ = fs::rename(&tmp, path);
    }
}

fn epoch_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    format!(
        "{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    )
}