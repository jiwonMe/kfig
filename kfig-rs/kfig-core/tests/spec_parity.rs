use std::fs;
use std::path::PathBuf;

use kfig_core::build;

fn solve_file(path: &PathBuf, starts: usize) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let panels = build(&text).map_err(|e| e.format())?;
    for mut p in panels {
        p.borrow_mut()
            .solve(starts, 0)
            .map_err(|e| e.format())?;
    }
    Ok(())
}

#[test]
fn hand_ports_subset_solves() {
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../specs");
    let subset = ["2022-sept-12-55.kfig", "2023-june-10-84.kfig"];
    for name in subset {
        let path = base.join(name);
        solve_file(&path, 5).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

#[test]
fn render_smoke_sept_12() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../specs/2022-sept-12-55.kfig");
    let text = fs::read_to_string(&path).unwrap();
    let svg = kfig_core::render::render_source(&text, 0).expect("render");
    assert!(svg.contains("<svg"));
    assert!(svg.contains("data-katex") || svg.contains("text"));
}