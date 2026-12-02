use std::sync::Mutex;
use std::time::Instant;

static SOLVE_DEADLINE: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Clone, Copy)]
pub struct SolveOpts {
    pub max_iter: usize,
    pub ftol: f64,
    pub xtol: f64,
    pub gtol: f64,
}

impl Default for SolveOpts {
    fn default() -> Self {
        Self {
            max_iter: 200,
            ftol: 1e-9,
            xtol: 1e-9,
            gtol: 1e-9,
        }
    }
}

pub fn set_solve_deadline(deadline: Option<Instant>) {
    if let Ok(mut g) = SOLVE_DEADLINE.lock() {
        *g = deadline;
    }
}

pub(crate) fn past_solve_deadline() -> bool {
    SOLVE_DEADLINE
        .lock()
        .ok()
        .and_then(|g| *g)
        .map(|d| Instant::now() >= d)
        .unwrap_or(false)
}

/// Dense LM aligned with Python `least_squares` nfev budgets (homotopy passes use `max_iter` as cap).
pub fn lm_solve(
    mut resid: impl FnMut(&[f64]) -> Vec<f64>,
    x0: &[f64],
    opts: SolveOpts,
) -> Result<Vec<f64>, ()> {
    let mut x = x0.to_vec();
    let n = x.len();
    if n == 0 {
        return Ok(x);
    }
    let mut lambda = 1e-3;
    let eps = 1e-5_f64.min(1e-3 / (n as f64).sqrt());
    let budget = opts.max_iter.max(n + 5);
    let mut nfev = 0usize;
    let mut r0 = resid(&x);
    nfev += 1;
    let mut cost = r0.iter().map(|v| v * v).sum::<f64>();
    while nfev < budget {
        if past_solve_deadline() {
            return Ok(x);
        }
        let m = r0.len();
        let mut j = vec![vec![0.0; n]; m];
        for jcol in 0..n {
            if nfev >= budget {
                return Ok(x);
            }
            let mut xp = x.clone();
            xp[jcol] += eps;
            let rp = resid(&xp);
            nfev += 1;
            for i in 0..m {
                j[i][jcol] = (rp[i] - r0[i]) / eps;
            }
        }
        let mut jtj = vec![vec![0.0; n]; n];
        let mut jtr = vec![0.0; n];
        for i in 0..n {
            for k in 0..n {
                for row in 0..m {
                    jtj[i][k] += j[row][i] * j[row][k];
                }
            }
            for row in 0..m {
                jtr[i] += j[row][i] * r0[row];
            }
            jtj[i][i] += lambda;
        }
        let grad = jtr.iter().map(|v| v * v).sum::<f64>().sqrt();
        if grad < opts.gtol && cost.sqrt() < opts.ftol {
            return Ok(x);
        }
        let rhs: Vec<f64> = jtr.iter().map(|v| -*v).collect();
        let dx = solve_sym(jtj, rhs)?;
        let dx_norm: f64 = dx.iter().map(|v| v * v).sum::<f64>().sqrt();
        if dx_norm < opts.xtol && cost.sqrt() < opts.ftol {
            return Ok(x);
        }
        let xnew: Vec<f64> = x.iter().zip(&dx).map(|(a, d)| a + d).collect();
        if nfev >= budget {
            return Ok(x);
        }
        let rnew = resid(&xnew);
        nfev += 1;
        let cnew = rnew.iter().map(|v| v * v).sum::<f64>();
        if cnew < cost {
            x = xnew;
            r0 = rnew;
            cost = cnew;
            lambda *= 0.5;
            if cost.sqrt() < opts.ftol || cost < 1e-24 {
                return Ok(x);
            }
        } else {
            lambda *= 2.0;
            if lambda > 1e12 {
                return Ok(x);
            }
        }
    }
    Ok(x)
}

/// Gauss–Newton polish with backtracking (no LM damping; ignores solve deadline).
pub fn gn_polish(
    mut resid: impl FnMut(&[f64]) -> Vec<f64>,
    x0: &[f64],
    opts: SolveOpts,
) -> Result<Vec<f64>, ()> {
    let mut x = x0.to_vec();
    let n = x.len();
    if n == 0 {
        return Ok(x);
    }
    let eps = 1e-6_f64.min(1e-3 / (n as f64).sqrt());
    let budget = opts.max_iter.max(n + 5);
    let mut nfev = 0usize;
    let mut r0 = resid(&x);
    nfev += 1;
    let mut cost = r0.iter().map(|v| v * v).sum::<f64>();
    let tiny = 1e-14;
    while nfev < budget {
        let m = r0.len();
        let mut j = vec![vec![0.0; n]; m];
        for jcol in 0..n {
            if nfev >= budget {
                return Ok(x);
            }
            let mut xp = x.clone();
            xp[jcol] += eps;
            let rp = resid(&xp);
            nfev += 1;
            for i in 0..m {
                j[i][jcol] = (rp[i] - r0[i]) / eps;
            }
        }
        let mut jtj = vec![vec![0.0; n]; n];
        let mut jtr = vec![0.0; n];
        for i in 0..n {
            for k in 0..n {
                for row in 0..m {
                    jtj[i][k] += j[row][i] * j[row][k];
                }
            }
            for row in 0..m {
                jtr[i] += j[row][i] * r0[row];
            }
            jtj[i][i] += tiny;
        }
        if jtr.iter().map(|v| v * v).sum::<f64>().sqrt() < opts.gtol && cost.sqrt() < opts.ftol {
            return Ok(x);
        }
        let rhs: Vec<f64> = jtr.iter().map(|v| -*v).collect();
        let dx = solve_sym(jtj, rhs)?;
        let mut alpha = 1.0;
        let mut improved = false;
        while alpha > 1e-5 {
            if nfev >= budget {
                break;
            }
            let xnew: Vec<f64> = x.iter().zip(&dx).map(|(a, d)| a + alpha * d).collect();
            let rnew = resid(&xnew);
            nfev += 1;
            let cnew = rnew.iter().map(|v| v * v).sum::<f64>();
            if cnew < cost {
                x = xnew;
                r0 = rnew;
                cost = cnew;
                improved = true;
                if cost.sqrt() < opts.ftol {
                    return Ok(x);
                }
                break;
            }
            alpha *= 0.5;
        }
        if !improved {
            return Ok(x);
        }
    }
    Ok(x)
}

fn solve_sym(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Result<Vec<f64>, ()> {
    let n = b.len();
    let mut x = vec![0.0; n];
    for i in 0..n {
        let mut piv = i;
        for r in i + 1..n {
            if a[r][i].abs() > a[piv][i].abs() {
                piv = r;
            }
        }
        if a[piv][i].abs() < 1e-18 {
            return Err(());
        }
        a.swap(i, piv);
        b.swap(i, piv);
        let d = a[i][i];
        for r in i + 1..n {
            let f = a[r][i] / d;
            for c in i..n {
                a[r][c] -= f * a[i][c];
            }
            b[r] -= f * b[i];
        }
    }
    for i in (0..n).rev() {
        let mut s = b[i];
        for c in i + 1..n {
            s -= a[i][c] * x[c];
        }
        x[i] = s / a[i][i];
    }
    Ok(x)
}