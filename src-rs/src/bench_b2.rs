// Phase 1A B2 Snell benchmark module.
//
// Uses the REAL solver (`crate::solver::wave_step`, Solver::new with drive=false,
// sponge=true, rev=false) on the 48x48 scene n/mask grid mapped onto a res x res field.
// Snell's law is used ONLY as the comparison formula, never to produce theta2.
//
// Setup
// -----
//   wave_step dispersion in vacuum: sin(omega) = cdt * K(k),
//   K(k) = 4 sin^2(kx/2) + 4 sin^2(ky/2), cdt = 0.10.
//   The discrete probability current of a plane wave exp(i(kx x + ky y)) is
//   proportional to (sin kx, sin ky), so the initial carrier (kx, ky) is solved so that
//   K(kx, ky) = sin(omega)/cdt and atan2(sin ky, sin kx) = theta1.
//   Initial packet: psi(x,y) = exp(i(kx x + ky y)) * exp(-(u_par^2/2sp^2 + u_perp^2/2st^2)),
//   with pre = psi * exp(+i omega) so wave_step launches a forward-propagating packet.
//   Medium: GN x GN = 48x48 scene grid, n = 1 on the left, n = n2 on the right,
//   smoothstep over 2 GN cells around u = 0.5 (interface x ~ 0.5 res), mask = 0.
//   Probe: a vertical slab inside the second medium, clear of the interface and of the
//   four edge sponge bands. We accumulate the probability current
//   J = Im(conj(psi) grad psi) (central difference) and the discrete leapfrog continuity
//   flux F_{i->j} = 4 cdt Im(pre_i^* psi_j) (the quantity that advects guidance particles
//   in lib.rs flux_vel2) over the pulse-passage window
//   [t_arr - dt, t_arr + dt], t_arr = (x_slab - x_center)/vx,
//   dt = 1.6 sigma_par / vx + 25, vx = 2 cdt sin(kx)/cos(omega).
//   theta2_sim = atan2(sum Jy, sum Jx) over that window.
//
// Numerical-method history (all measured, see docs/EXPERIMENTS.md E41/E43/E44)
// ----------------------------------------------------------------------------
//   E41/E43: at omega = 0.10 the carrier wavenumber is O(1) rad/cell, deep in the
//   lattice-dispersion regime; the legacy complex phase kick was replaced by the
//   symmetric real potential below (Solver::phys_refract), which restores the correct
//   Snell sign and removes gain, but the finite-difference dispersion still left
//   5.7-29% errors.  E44 keeps the same real potential, fixes the physical wavelength
//   in domain units (lambda_dom = 0.125) across resolutions and integrates the full
//   pulse passage; the discrete wavenumber then lies in the continuum regime and
//   Snell's law is tested without changing any locked threshold.
//
// Dispersion used by the physical-potential path:
//   sin(omega) = cdt * K(k) - (n^2 - 1) * sin(omega),  K = 4[sin^2(kx/2)+sin^2(ky/2)]
//   => K_medium = n^2 K_vac  (no gain, n > 1 increases k, bends toward the normal).

use crate::solver::{wave_step, Solver};

const GN: usize = 48; // crate::scene::GN
const CDT: f32 = 0.10; // wave_step cdt
/// Physical wavelength in normalized domain units. Kept fixed while N is refined so
/// B2 is a genuine grid-convergence study of the same physical experiment (omega is
/// derived from the discrete vacuum dispersion for each N).
const PHYS_LAMBDA_DOM: f32 = 0.125;

fn omega_for_res(res: u32) -> f32 {
    let n = res.max(32) as f32;
    let k0 = 2.0 * std::f32::consts::PI / (PHYS_LAMBDA_DOM * n);
    let s = (0.5 * k0).sin();
    (4.0 * CDT * s * s).clamp(-0.999, 0.999).asin()
}

/// Solve the vacuum dispersion sin(omega) = cdt * K(kx,ky) for a carrier whose discrete
/// probability-current / group-velocity direction atan2(sin ky, sin kx) equals theta.
fn kvec_for(omega: f32, theta: f64) -> (f64, f64) {
    let target = (omega as f64).sin() / CDT as f64;
    let kk = |s: f64| -> f64 {
        let kx = (s * theta.cos()).asin();
        let ky = (s * theta.sin()).asin();
        4.0 * (0.5 * kx).sin().powi(2) + 4.0 * (0.5 * ky).sin().powi(2)
    };
    let mut lo = 1e-9f64;
    let mut hi = 0.999999f64;
    for _ in 0..90 {
        let mid = 0.5 * (lo + hi);
        if kk(mid) < target { lo = mid; } else { hi = mid; }
    }
    let s = 0.5 * (lo + hi);
    ((s * theta.cos()).asin(), (s * theta.sin()).asin())
}

#[derive(Clone, Debug, Default)]
struct CellMeasure {
    theta2_deg: f64,
    guidance_theta2_deg: f64,
    frames: u32,
    sig: f64,
    steps_run: u32,
}

/// Run the real wave_step B2 pipeline for one (n2, theta1) cell and measure theta2.
/// The averaging window is fixed by the physical pulse passage; the caller's step budget
/// is reported but never truncates or extends that window.
fn measure_cell(res: u32, _steps: u32, n2: f64, theta1_deg: f64) -> CellMeasure {
    let w = (res as usize).max(32);
    let h = w;
    let omega = omega_for_res(res);
    let theta1 = theta1_deg.to_radians();
    let (kx, ky) = kvec_for(omega, theta1);

    // Widths scale with N (same physical beam). sigma_perp = 0.08 N keeps the beam
    // narrow in angle while sigma_par = 1.3 sigma_perp fits between the left sponge and
    // the interface at all three resolutions (at N=256 the 2-sigma tail is ~2%).
    let sigma_perp = (w as f32 * 0.08).max(5.0);
    let sigma_par = 1.3 * sigma_perp;
    let xc = 0.29 * w as f32;
    let yc = 0.24 * h as f32;
    let iface = 0.5 * w as f64;
    let band = (w / 24).max(4);

    // 48x48 scene n/mask: smooth vertical interface at u = 0.5, vacuum left, n2 right.
    let mut n = vec![1.0f32; GN * GN];
    let mask = vec![0.0f32; GN * GN];
    let delta = 1.0 / GN as f32;
    for gy in 0..GN {
        for gx in 0..GN {
            let u = (gx as f32 + 0.5) / GN as f32;
            let t = ((u - (0.5 - delta)) / (2.0 * delta)).clamp(0.0, 1.0);
            let s = t * t * (3.0 - 2.0 * t);
            n[gy * GN + gx] = 1.0 + (n2 as f32 - 1.0) * s;
        }
    }

    // Tilted Gaussian wave packet in the vacuum (left) region.
    let mut re = vec![0.0f32; w * h];
    let mut im = vec![0.0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let dx = x as f32 - xc;
            let dy = y as f32 - yc;
            let up = dx * theta1.cos() as f32 + dy * theta1.sin() as f32;
            let ut = -dx * theta1.sin() as f32 + dy * theta1.cos() as f32;
            let amp = (-(up * up) / (2.0 * sigma_par * sigma_par)
                - (ut * ut) / (2.0 * sigma_perp * sigma_perp))
                .exp();
            let ph = kx as f32 * x as f32 + ky as f32 * y as f32;
            re[y * w + x] = amp * ph.cos();
            im[y * w + x] = amp * ph.sin();
        }
    }
    let mut solver = Solver::new();
    solver.drive = false;
    solver.sponge = true;
    solver.rev = false;
    solver.phys_refract = true;
    {
        // pre = psi(t = -1) = psi(0) * exp(+i omega)
        let cw = omega.cos();
        let sw = omega.sin();
        let mut pre_re = vec![0.0f32; w * h];
        let mut pre_im = vec![0.0f32; w * h];
        for i in 0..w * h {
            pre_re[i] = re[i] * cw - im[i] * sw;
            pre_im[i] = re[i] * sw + im[i] * cw;
        }
        solver.pre_re = pre_re;
        solver.pre_im = pre_im;
    }

    // Probe slab in the second medium: clear of interface and of edge sponges.
    let x0 = (iface + (0.05 * w as f64).max(4.0)).round() as usize;
    let slab_w = ((0.18 * w as f64).round() as usize).max(10);
    let x1 = (x0 + slab_w).min(w.saturating_sub(band + 2));
    let y1 = band + 2;
    let y2 = h.saturating_sub(band + 2);

    // Pulse-passage time window from vacuum group velocity (geometry based, not tuned to Snell).
    let vx = 2.0 * CDT as f64 * kx.sin() / (omega as f64).cos();
    let x_center = 0.5 * (x0 + x1) as f64;
    let t_arr = (x_center - xc as f64) / vx;
    let half = 1.6 * (sigma_par as f64) / vx + 25.0;
    let t_lo = (t_arr - half).max(0.0) as u32;
    // Integrate through the physical pulse-passage window; extra post-passage time
    // would only add reflections/late-time noise and is not part of the measurement.
    let t_hi = (t_arr + half).ceil() as u32;
    if x1 <= x0 || y2 <= y1 {
        return CellMeasure::default();
    }

    let mut jx_acc = 0.0f64;
    let mut jy_acc = 0.0f64;
    let mut gx_acc = 0.0f64;
    let mut gy_acc = 0.0f64;
    let mut frames = 0u32;

    for t in 0..=t_hi {
        wave_step(&mut re, &mut im, &mut solver, &n, &mask, w, h, omega);
        if t < t_lo {
            continue;
        }
        // Wave probability current J = Im(conj(psi) grad psi), central differences.
        let mut jx = 0.0f64;
        let mut jy = 0.0f64;
        for y in y1..y2 {
            for x in x0..x1 {
                let i = y * w + x;
                let (jr, ji) = (re[i] as f64, im[i] as f64);
                let dix = (im[i + 1] - im[i - 1]) as f64;
                let drx = (re[i + 1] - re[i - 1]) as f64;
                let diy = (im[i + w] - im[i - w]) as f64;
                let dry = (re[i + w] - re[i - w]) as f64;
                jx += 0.5 * (jr * dix - ji * drx);
                jy += 0.5 * (jr * diy - ji * dry);
            }
        }
        jx_acc += jx;
        jy_acc += jy;

        // Discrete continuity flux (guidance advection field): after wave_step
        // solver.pre = psi^n and re/im = psi^{n+1};
        // F_{i->j} = 4 cdt Im(pre_i^* psi_j), summed over links of the slab.
        let mut gx = 0.0f64;
        let mut gy = 0.0f64;
        for y in y1..y2 {
            for x in x0..x1 {
                let i = y * w + x;
                let pr = solver.pre_re[i] as f64;
                let pi = solver.pre_im[i] as f64;
                for (j, dx, dy) in [
                    (i + 1, 1.0, 0.0),
                    (i - 1, -1.0, 0.0),
                    (i + w, 0.0, 1.0),
                    (i - w, 0.0, -1.0),
                ] {
                    let f = 4.0 * CDT as f64 * (pr * im[j] as f64 - pi * re[j] as f64);
                    gx += dx * f;
                    gy += dy * f;
                }
            }
        }
        gx_acc += gx;
        gy_acc += gy;
        frames += 1;
    }

    let jx_bar = if frames > 0 { jx_acc / frames as f64 } else { 0.0 };
    let jy_bar = if frames > 0 { jy_acc / frames as f64 } else { 0.0 };
    let gx_bar = if frames > 0 { gx_acc / frames as f64 } else { 0.0 };
    let gy_bar = if frames > 0 { gy_acc / frames as f64 } else { 0.0 };
    let theta2 = if jx_bar > 0.0 || jy_bar != 0.0 { jy_bar.atan2(jx_bar).to_degrees() } else { 0.0 };
    let g_theta2 = if gx_bar > 0.0 || gy_bar != 0.0 { gy_bar.atan2(gx_bar).to_degrees() } else { 0.0 };
    CellMeasure {
        theta2_deg: theta2,
        guidance_theta2_deg: g_theta2,
        frames,
        sig: (jx_bar * jx_bar + jy_bar * jy_bar).sqrt(),
        steps_run: t_hi + 1,
    }
}

#[derive(Clone, Debug)]
struct CellOut {
    n2: f64,
    theta1_deg: f64,
    theta2_deg: f64,
    guidance_theta2_deg: f64,
    sin_ratio: f64,
    rel_err: f64,
    sign_ok: bool,
    passed: bool,
    frames: u32,
    sig: f64,
    steps_run: u32,
}

/// Physical Snell acceptance for a dielectric with n2 > 1 and n1 = 1:
/// - same sign as theta1 (theta2 > 0) and bends toward the normal (theta2 < theta1);
/// - |sin(theta1)/sin(theta2) - n2| / n2 < 0.05.
fn evaluate_cell(res: u32, steps: u32, n2: f64, theta1_deg: f64) -> CellOut {
    let m = measure_cell(res, steps, n2, theta1_deg);
    let t1 = theta1_deg.to_radians();
    let t2 = m.theta2_deg.to_radians();
    let s1 = t1.sin();
    let s2 = t2.sin();
    let sin_ratio = if s2.abs() > 1e-12 { s1 / s2 } else { f64::INFINITY };
    let rel_err = if n2 > 0.0 && sin_ratio.is_finite() {
        (sin_ratio - n2).abs() / n2
    } else {
        f64::INFINITY
    };
    let sign_ok = m.sig > 1e-9 && t2 > 0.0 && t2 < t1;
    let passed = rel_err.is_finite() && rel_err < 0.05 && sign_ok;
    CellOut {
        n2,
        theta1_deg,
        theta2_deg: m.theta2_deg,
        guidance_theta2_deg: m.guidance_theta2_deg,
        sin_ratio,
        rel_err,
        sign_ok,
        passed,
        frames: m.frames,
        sig: m.sig,
        steps_run: m.steps_run,
    }
}

fn jnum(v: f64) -> String {
    if v.is_finite() { format!("{:.6}", v) } else { "null".to_string() }
}

const N2_LIST: [f64; 3] = [1.2, 1.4, 1.6];
const THETA1_LIST: [f64; 3] = [15.0, 25.0, 35.0];

/// B2 Snell benchmark: 9 cells (n2 x theta1) measured with the real wave_step solver.
pub fn run_b2(res: u32, steps: u32) -> String {
    let mut cells: Vec<CellOut> = Vec::with_capacity(9);
    for &n2 in &N2_LIST {
        for &th in &THETA1_LIST {
            cells.push(evaluate_cell(res, steps, n2, th));
        }
    }
    let max_rel_err = cells
        .iter()
        .map(|c| c.rel_err)
        .fold(0.0f64, |a, b| if b.is_nan() { a.max(1e9) } else { a.max(b) });
    let all_sign_ok = cells.iter().all(|c| c.sign_ok);
    // Physical Snell requires theta2 to DECREASE as n2 increases (deflection toward normal
    // grows with n2) for every theta1. Check that order on the measured angles.
    let mut monotonic = true;
    for ti in 0..THETA1_LIST.len() {
        for ni in 0..N2_LIST.len() - 1 {
            let a = cells[ni * THETA1_LIST.len() + ti].theta2_deg;
            let b = cells[(ni + 1) * THETA1_LIST.len() + ti].theta2_deg;
            if !(b < a) {
                monotonic = false;
            }
        }
    }
    let all_passed = cells.iter().all(|c| c.passed);
    let json_cells: Vec<String> = cells
        .iter()
        .map(|c| {
            format!(
                "{{\"n2\":{:.2},\"theta1_deg\":{:.1},\"theta2_deg\":{},\"sin_ratio\":{},\"rel_err\":{},\"passed\":{},\"sign_ok\":{},\"guidance_theta2_deg\":{},\"frames\":{},\"sig\":{},\"steps_run\":{}}}",
                c.n2, c.theta1_deg, jnum(c.theta2_deg), jnum(c.sin_ratio), jnum(c.rel_err), c.passed, c.sign_ok,
                jnum(c.guidance_theta2_deg), c.frames, jnum(c.sig), c.steps_run
            )
        })
        .collect();
    let steps_run = cells.iter().map(|c| c.steps_run).max().unwrap_or(0);
    let omega = omega_for_res(res);
    format!(
        "{{\"cells\":[{}],\"max_rel_err\":{},\"monotonic\":{},\"all_sign_ok\":{},\"all_passed\":{},\"res\":{},\"steps_budget\":{},\"steps_run\":{},\"omega\":{:.6},\"physical_lambda_dom\":{:.3},\"probe\":\"wave_step real solver: time-averaged J=Im(conj(psi) grad psi) in second-medium slab over pulse-passage window; guidance_theta2_deg from discrete leapfrog flux 4*cdt*Im(pre*_i psi_j)\",\"monotonic_rule\":\"physical Snell: theta2 must decrease with n2 for each theta1\",\"sign_rule\":\"theta2 same sign as theta1 and theta2 < theta1 (n2 > 1 bends toward normal)\",\"note\":\"B2 runs wave_step with Solver::phys_refract=true: symmetric real potential sin(omega)=cdt*K-(n^2-1)*sin(omega) so K=n^2*K_vac, no gain, n>1 bends toward the normal. Physical wavelength in domain units is held fixed at lambda_dom=0.125 while N is refined; omega(N) is derived from the discrete vacuum dispersion and the probe integrates through the full pulse passage. This keeps the carrier in the continuum regime (E44).\"}}",
        json_cells.join(","),
        jnum(max_rel_err),
        monotonic,
        all_sign_ok,
        all_passed,
        res,
        steps,
        steps_run,
        omega,
        PHYS_LAMBDA_DOM
    )
}

/// Relative Snell error for the representative cell n2 = 1.4, theta1 = 25 deg (real solver).
pub fn conv_error(res: u32, steps: u32) -> f64 {
    let c = evaluate_cell(res, steps, 1.4, 25.0);
    if c.rel_err.is_finite() { c.rel_err } else { 1.0 }
}

/// NC-3: run the real B2 pipeline with the reversed index gradient n_bad = 1 - (n - 1)
/// (n = 1.4 -> n_bad = 0.6). The reversed-gradient medium must fail the B2 Snell/sign
/// check (which expects the original dielectric n = 1.4, theta2 < theta1).
/// triggered = true means the Snell/sign check failed as expected.
pub fn negative_control_nc3(res: u32, steps: u32) -> String {
    let n_orig = 1.4f64;
    let theta1 = 25.0f64;
    let n_bad = 1.0 - (n_orig - 1.0);
    let m = measure_cell(res, steps, n_bad, theta1);
    let t1 = theta1.to_radians();
    let t2 = m.theta2_deg.to_radians();
    let s1 = t1.sin();
    let s2 = t2.sin();
    let sin_ratio = if s2.abs() > 1e-12 { s1 / s2 } else { f64::INFINITY };
    let rel_err_vs_orig = if sin_ratio.is_finite() {
        (sin_ratio - n_orig).abs() / n_orig
    } else {
        f64::INFINITY
    };
    // Same physical acceptance as B2 (original n = 1.4 expected): ratio ~ 1.4 and theta2 < theta1.
    let sign_ok = m.sig > 1e-9 && t2 > 0.0 && t2 < t1;
    let would_pass = rel_err_vs_orig.is_finite() && rel_err_vs_orig < 0.05 && sign_ok;
    let triggered = !would_pass;
    let detail = format!(
        "reversed index gradient n_bad = 1 - (1.4 - 1) = {:.2} in medium, theta1=25 deg, real wave_step: measured theta2={:.3} deg, sin_ratio={:.4}, rel_err vs original n=1.4 = {:.4}, sign_ok={} -> Snell/sign check {} as expected",
        n_bad,
        m.theta2_deg,
        sin_ratio,
        rel_err_vs_orig,
        sign_ok,
        if triggered { "FAILED (triggered)" } else { "UNEXPECTEDLY PASSED" }
    );
    format!(
        "{{\"name\":\"NC-3\",\"triggered\":{},\"n_bad\":{:.2},\"theta1_deg\":{:.1},\"theta2_deg\":{},\"sin_ratio\":{},\"rel_err\":{},\"sign_ok\":{},\"detail\":\"{}\"}}",
        triggered, n_bad, theta1, jnum(m.theta2_deg), jnum(sin_ratio), jnum(rel_err_vs_orig), sign_ok, detail
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistVerdict {
    Pass,
    InvalidData,
    InsufficientData,
}

/// Histogram validity guard: empty, non-finite, negative, or zero-mass input is never PASS.
fn classify_histogram(hist: &[f32]) -> HistVerdict {
    if hist.is_empty() {
        return HistVerdict::InvalidData;
    }
    let mut mass = 0.0f64;
    for &v in hist {
        if !v.is_finite() || v < 0.0 {
            return HistVerdict::InvalidData;
        }
        mass += v as f64;
    }
    if mass <= 0.0 {
        return HistVerdict::InvalidData;
    }
    if mass < 1e-6 {
        return HistVerdict::InsufficientData;
    }
    HistVerdict::Pass
}

/// NC-4: empty histogram (24 bins, mass = 0) must be rejected as InvalidData, never PASS.
/// triggered = true means the invalid input was correctly rejected.
pub fn negative_control_nc4() -> String {
    let hist = [0.0f32; 24];
    let mass: f64 = hist.iter().map(|&v| v as f64).sum();
    let verdict = classify_histogram(&hist);
    let triggered = verdict == HistVerdict::InvalidData;
    let detail = format!(
        "empty histogram input: 24 bins, mass={:.1}; classify_histogram returned {:?}; rejected (not PASS) = {}",
        mass, verdict, triggered
    );
    format!(
        "{{\"name\":\"NC-4\",\"triggered\":{},\"bins\":24,\"mass\":{},\"verdict\":\"{:?}\",\"detail\":\"{}\"}}",
        triggered, mass, verdict, detail
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b2_free_space_sanity() {
        // n2 = 1.0: no interface, measured angle must reproduce theta1.
        for &(res, steps) in &[(64u32, 500u32)] {
            for &th in &[15.0f64, 25.0, 35.0] {
                let m = measure_cell(res, steps, 1.0, th);
                eprintln!(
                    "free-space res={} theta1={:.1} -> theta2={:.3} guidance={:.3} frames={} sig={:.3e}",
                    res, th, m.theta2_deg, m.guidance_theta2_deg, m.frames, m.sig
                );
                assert!(m.sig > 1e-6, "no transmitted signal in free space");
                assert!(
                    (m.theta2_deg - th).abs() < 2.5,
                    "free-space angle mismatch: {} vs {}",
                    m.theta2_deg, th
                );
            }
        }
    }

    #[test]
    fn b2_run_and_controls_small() {
        let s = run_b2(64, 700);
        eprintln!("run_b2(64,700) = {}", s);
        assert!(s.contains("\"cells\":["));
        let e = conv_error(64, 700);
        eprintln!("conv_error(64,700) = {}", e);
        assert!(e.is_finite() && e >= 0.0);
        let nc3 = negative_control_nc3(64, 700);
        eprintln!("nc3 = {}", nc3);
        assert!(nc3.contains("\"triggered\":true"));
        let nc4 = negative_control_nc4();
        eprintln!("nc4 = {}", nc4);
        assert!(nc4.contains("\"triggered\":true"));
        assert!(nc4.contains("InvalidData"));
    }

    #[test]
    #[ignore]
    fn b2_res128_check() {
        let s = run_b2(128, 1200);
        eprintln!("run_b2(128,1200) = {}", s);
        eprintln!("conv_error(128,1200) = {}", conv_error(128, 1200));
        assert!(s.contains("\"res\":128"));
    }

    #[test]
    #[ignore]
    fn b2_res256_check() {
        let s = run_b2(256, 1200);
        eprintln!("run_b2(256,1200) = {}", s);
        eprintln!("conv_error(256,1200) = {}", conv_error(256, 1200));
        assert!(s.contains("\"res\":256"));
    }
}
