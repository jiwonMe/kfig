use crate::error::KFigError;
use crate::geom::GeoFail;

use super::super::value::Env;
use super::Panel;

pub fn run(p: &mut Panel) -> Result<Env, KFigError> {
    let env = p.env_from(&p.x, true)?;
    p.env = env.clone();
    let refv = p.ref_len(&env);
    p.violations.clear();
    for st in &p.facts.clone() {
        if st.soft {
            continue;
        }
        match p.fact_res(st, &env) {
            Ok(r) => {
                let v = r.iter().map(|x| x.abs()).fold(0.0, f64::max);
                if v > 1e-4 * refv.max(1.0) {
                    p.violations.push((st.clone(), v, None));
                }
            }
            Err(_) => {}
        }
    }
    p.dof.clear();
    Ok(env)
}