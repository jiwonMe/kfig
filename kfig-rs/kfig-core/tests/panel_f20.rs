use kfig_core::build;

#[test]
fn f20_panel_has_onpar() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/figures/2021-sept-가형-p11-q28-f20/spec.kfig");
    let text = std::fs::read_to_string(&path).unwrap();
    let panels = build(&text).unwrap();
    let p = panels[0].borrow();
    assert!(p.defs.contains_key("P"));
    assert!(p.param_names.iter().any(|n| n.starts_with("_u_")));
}

#[test]
fn f20_env_from_python_solution() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/figures/2021-sept-가형-p11-q28-f20/spec.kfig");
    let text = std::fs::read_to_string(&path).unwrap();
    let panels = build(&text).unwrap();
    let p = panels[0].borrow();
    let x = [
        -0.97416402,
        -0.32127516,
        1.02583598,
        -0.32127516,
        -0.31212417,
        1.66385808,
        -0.76072192,
    ];
    match p.env_from(&x, false) {
        Ok(_) => {}
        Err(e) => panic!("{}", e.format()),
    }
}