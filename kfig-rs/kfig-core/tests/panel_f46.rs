use kfig_core::build;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64;

#[test]
fn f46_env_from_has_probe() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/figures/2022-sept-기하-p3-q10-f46/spec.kfig");
    let text = std::fs::read_to_string(&path).unwrap();
    let panels = build(&text).unwrap();
    let p = panels[0].borrow();
    let nv = p.nvars();
    let mut rng = Pcg64::seed_from_u64(9);
    let mut hit = 0;
    for _ in 0..80 {
        let x: Vec<f64> = (0..nv).map(|_| rng.gen()).collect();
        if p.env_from(&x, false).is_ok() {
            hit += 1;
        }
    }
    assert!(hit > 0, "meet(graph,graph) tangency should yield some constructible probes");
}