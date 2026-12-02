use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::rust_export::FigureStatus;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct GateFile {
    pub min_solve_ok: usize,
    pub min_render_ok: usize,
    pub protected: HashMap<String, ProtectedRow>,
}

#[derive(Deserialize)]
pub struct ProtectedRow {
    pub solve_ok: bool,
    pub render_ok: bool,
    #[serde(default)]
    pub judge_pass: bool,
}

#[derive(Deserialize)]
struct StatusFile {
    solve_ok: usize,
    render_ok: usize,
    rows: Vec<FigureStatus>,
}

pub fn protected_regressions(status_path: &Path, gate_path: &Path) -> Vec<String> {
    let gate: GateFile = serde_json::from_str(&fs::read_to_string(gate_path).expect("gate"))
        .expect("parse gate");
    let status: StatusFile = serde_json::from_str(&fs::read_to_string(status_path).expect("status"))
        .expect("parse status");
    let cur: HashMap<_, _> = status.rows.iter().map(|r| (r.fid.clone(), r)).collect();
    let mut out = Vec::new();
    for (fid, prot) in &gate.protected {
        let Some(row) = cur.get(fid) else {
            continue;
        };
        if prot.solve_ok && !row.solve_ok {
            out.push(fid.clone());
        } else if prot.render_ok && !row.render_ok {
            out.push(fid.clone());
        } else if prot.judge_pass && row.error.as_deref() == Some("TIMEOUT") {
            out.push(fid.clone());
        }
    }
    out
}

pub fn check_at(status_path: &Path, gate_path: &Path) -> (bool, Vec<String>) {
    let gate: GateFile = serde_json::from_str(&fs::read_to_string(gate_path).expect("gate"))
        .expect("parse gate");
    let status: StatusFile = serde_json::from_str(&fs::read_to_string(status_path).expect("status"))
        .expect("parse status");
    let mut regressed = Vec::new();
    if status.solve_ok < gate.min_solve_ok {
        regressed.push(format!(
            "aggregate solve_ok {} < {}",
            status.solve_ok, gate.min_solve_ok
        ));
    }
    if status.render_ok < gate.min_render_ok {
        regressed.push(format!(
            "aggregate render_ok {} < {}",
            status.render_ok, gate.min_render_ok
        ));
    }
    let cur: HashMap<_, _> = status.rows.iter().map(|r| (r.fid.clone(), r)).collect();
    for (fid, prot) in &gate.protected {
        let Some(row) = cur.get(fid) else {
            continue;
        };
        if prot.solve_ok && !row.solve_ok {
            regressed.push(format!("{fid}: solve_ok false (was true)"));
        }
        if prot.render_ok && !row.render_ok {
            let err = row.error.as_deref().unwrap_or("?");
            regressed.push(format!("{fid}: render_ok false ({err})"));
        }
        if prot.judge_pass && row.error.as_deref() == Some("TIMEOUT") {
            regressed.push(format!("{fid}: TIMEOUT (judge pass)"));
        }
    }
    (regressed.is_empty(), regressed)
}