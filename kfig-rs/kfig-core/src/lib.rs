pub mod coverage_metric;
pub mod ast;
pub mod constants;
pub mod error;
pub mod geom;
pub mod lex;
pub mod model;
pub mod parse;
pub mod parse_line;
pub mod program;
pub mod render;
pub mod regression_gate;
pub mod rust_export;
pub mod scene;

pub use ast::*;
pub use error::KFigError;
pub use model::build;
pub use model::{Evaluator, Env, Panel, UserFn, Value};
pub use program::parse_program;
pub use render::{render_from_panels, render_panels, render_source};
pub use rust_export::{solve_render_export, FigureStatus};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_basic_kinds() {
        let text = concat!(
            "A = (0, 0)\n",
            "B = (1, 0)\n",
            "segment(A, B) dashed\n",
            "f(x) = 2x + 1\n",
            "param t in (0, 1)\n",
            "prefer x(A) < 1\n",
            r#"label(A, "\mathrm{A}")"#
        );
        let stmts = parse_program(text).expect("parse");
        assert!(stmts.iter().any(|s| s.kind == "assign" && s.name.as_deref() == Some("A")));
        assert!(stmts.iter().any(|s| s.kind == "param" && s.name.as_deref() == Some("t")));
        assert!(stmts.iter().any(|s| s.kind == "fundef" && s.name.as_deref() == Some("f")));
        assert!(stmts.iter().any(|s| s.kind == "fact" && s.soft));
        assert!(stmts.iter().any(|s| s.kind == "draw" && s.mods.iter().any(|m| m == "dashed")));
        assert!(stmts.iter().any(|s| s.kind == "annot" && s.name.as_deref() == Some("label")));
    }

    #[test]
    fn test_implicit_multiplication_and_deg() {
        let stmts = parse_program("C = rotate(B, A, 60deg)").unwrap();
        assert_eq!(stmts.len(), 1);
        let st = &stmts[0];
        assert_eq!(st.kind, "assign");
        if let Some(Expr::Call(call)) = &st.expr {
            assert_eq!(call.fn_name, "rotate");
        } else {
            panic!("expected call");
        }
    }

    #[test]
    fn test_abs_and_implicit_mult() {
        let stmts = parse_program("k = |AB| + 2|AC|").unwrap();
        assert_eq!(stmts[0].kind, "assign");
        if let Some(Expr::BinOp(b)) = &stmts[0].expr {
            assert_eq!(b.op, "+");
        } else {
            panic!("expected binop");
        }
    }

    #[test]
    fn test_piecewise_case_syntax() {
        let stmts = parse_program("f(x) = piecewise(x < 0: -x, else: x)").unwrap();
        assert_eq!(stmts[0].kind, "fundef");
    }

    #[test]
    fn test_for_loop_expansion() {
        let text = "P_0 = (0, 0)\nfor k in 0..2:\n    P_{k+1} = P_{k} + (k, 1)";
        let stmts = parse_program(text).unwrap();
        let assigns: Vec<_> = stmts.iter().filter(|s| s.kind == "assign").collect();
        assert_eq!(assigns.len(), 4, "P_0 plus P_1,P_2,P_3 from loop");
        assert!(assigns.iter().any(|s| s.name.as_deref() == Some("P_0")));
        assert!(assigns.iter().any(|s| s.name.as_deref() == Some("P_3")));
    }

    #[test]
    fn test_error_hint() {
        let err = parse_program("A = )").unwrap_err();
        assert!(err.format().contains("line 1:"));
    }

    #[test]
    fn test_spec_2022_sept_12_55_solves() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../specs/2022-sept-12-55.kfig");
        let text = std::fs::read_to_string(path).unwrap();
        let panels = build(&text).expect("compile");
        for p in panels {
            p.borrow_mut().solve(30, 0).expect("solve");
        }
    }

    #[test]
    fn test_render_simple_triangle_svg() {
        let text = concat!(
            "A = (0, 0)\n",
            "B = (3, 0)\n",
            "C = (1.5, 2.6)\n",
            "polygon(A, B, C)\n",
        );
        let svg = render_source(text, 0).expect("render");
        assert!(svg.contains("<svg"), "expected SVG root element");
    }
}
