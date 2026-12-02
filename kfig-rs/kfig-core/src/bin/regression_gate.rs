use kfig_core::regression_gate::check_at;
use std::path::PathBuf;

fn main() {
    let gate = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/regression_gate.json");
    let status = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../corpus/rust-renders/status.json");
    let (ok, regs) = check_at(&status, &gate);
    if ok {
        println!("regression gate OK");
        return;
    }
    for r in &regs {
        eprintln!("REGRESSION: {r}");
    }
    std::process::exit(1);
}