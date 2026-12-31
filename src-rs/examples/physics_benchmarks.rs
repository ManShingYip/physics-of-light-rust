// Phase 1A quantitative benchmark runner: B1 (double-slit scaling), B2 (Snell),
// B6 (grid convergence + mandatory negative controls). All physics values come from
// the real wave_engine solver modules; no analytic placeholders are used as results.
use std::time::{SystemTime, UNIX_EPOCH};

fn git_sha() -> String {
    std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .and_then(|o| if o.status.success() { Some(String::from_utf8_lossy(&o.stdout).trim().to_string()) } else { None })
        .unwrap_or_else(|| "unknown".to_string())
}

fn order_p(e_fine: f64, e_coarse: f64) -> f64 {
    if e_fine > 0.0 && e_coarse > 0.0 && e_fine != e_coarse {
        (e_coarse / e_fine).ln() / 2f64.ln()
    } else {
        f64::NAN
    }
}

fn triggered_count(s: &str) -> usize {
    let compact: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    compact.matches("\"triggered\":true").count()
}

fn fmt_f64(v: f64) -> String {
    if v.is_finite() { format!("{:.6}", v) } else { "null".to_string() }
}

fn fmt_vec(v: &[f64]) -> String {
    format!("[{}]", v.iter().map(|x| fmt_f64(*x)).collect::<Vec<_>>().join(","))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut mode = "ci".to_string();
    let mut out = "../bench/results.json".to_string();
    let mut steps: u32 = 1200;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" if i + 1 < args.len() => { mode = args[i + 1].clone(); i += 1; }
            "--out" if i + 1 < args.len() => { out = args[i + 1].clone(); i += 1; }
            "--steps" if i + 1 < args.len() => { steps = args[i + 1].parse().unwrap_or(1200); i += 1; }
            _ => {}
        }
        i += 1;
    }
    let res_list: Vec<u32> = match mode.as_str() {
        "full" => vec![64, 128, 256],
        _ => vec![64, 128],
    };
    println!("physics_benchmarks mode={} steps={} resolutions={:?}", mode, steps, res_list);

    // B1 + B2 at every resolution in the selected mode.
    let mut b1_by_res: Vec<(u32, String)> = Vec::new();
    let mut b2_by_res: Vec<(u32, String)> = Vec::new();
    for &n in &res_list {
        let t0 = SystemTime::now();
        let b1 = wave_engine::bench_b1::run_b1(n, steps);
        let ms1 = t0.elapsed().map(|d| d.as_millis()).unwrap_or(0);
        println!("B1 res={} done in {} ms", n, ms1);
        println!("  {}", b1);
        b1_by_res.push((n, b1));
        let t1 = SystemTime::now();
        let b2 = wave_engine::bench_b2::run_b2(n, steps);
        let ms2 = t1.elapsed().map(|d| d.as_millis()).unwrap_or(0);
        println!("B2 res={} done in {} ms", n, ms2);
        println!("  {}", b2);
        b2_by_res.push((n, b2));
    }

    // B6-A convergence errors and observed order p.
    let mut b1_errs = Vec::new();
    let mut b2_errs = Vec::new();
    for &n in &res_list {
        b1_errs.push(wave_engine::bench_b1::conv_error(n, steps));
        b2_errs.push(wave_engine::bench_b2::conv_error(n, steps));
    }
    let mut b1_orders = Vec::new();
    let mut b2_orders = Vec::new();
    for k in 0..res_list.len().saturating_sub(1) {
        b1_orders.push(order_p(b1_errs[k + 1], b1_errs[k]));
        b2_orders.push(order_p(b2_errs[k + 1], b2_errs[k]));
    }

    // B6-B mandatory negative controls (all must be triggered; otherwise exit 1).
    let nc_b1 = wave_engine::bench_b1::negative_controls(128, steps);
    let nc3 = wave_engine::bench_b2::negative_control_nc3(128, steps);
    let nc4 = wave_engine::bench_b2::negative_control_nc4();
    let nc1_count = triggered_count(&nc_b1);
    let nc3_ok = triggered_count(&nc3) == 1;
    let nc4_ok = triggered_count(&nc4) == 1;
    let all_nc_ok = nc1_count >= 2 && nc3_ok && nc4_ok;

    let ts = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut json = String::new();
    json.push_str("{\n");
    json.push_str(&format!("  \"mode\": \"{}\",\n", mode));
    json.push_str(&format!("  \"steps\": {},\n", steps));
    json.push_str(&format!("  \"resolutions\": {:?},\n", res_list));
    json.push_str(&format!("  \"git_sha\": \"{}\",\n", git_sha()));
    json.push_str("  \"prereg_tag\": \"prereg-v1\",\n");
    json.push_str(&format!("  \"timestamp_utc\": {},\n", ts));
    json.push_str("  \"uses_real_solver\": true,\n");
    json.push_str("  \"solver\": \"wave_engine crate::solver::wave_step + crate::flux_vel2\",\n");
    json.push_str("  \"B1_double_slit\": {\n    \"by_res\": [");
    for (k, (n, s)) in b1_by_res.iter().enumerate() {
        if k > 0 { json.push(','); }
        json.push_str(&format!("{{\"res\":{},\"result\":{}}}", n, s));
    }
    json.push_str("],\n");
    json.push_str(&format!("    \"convergence_errors\": {},\n", fmt_vec(&b1_errs)));
    json.push_str(&format!("    \"observed_convergence_order_p\": {},\n", fmt_vec(&b1_orders)));
    json.push_str("    \"convergence_note\": \"p = log(e_coarse/e_fine)/log(2), pairs over resolutions in ascending order\"\n  },\n");
    json.push_str("  \"B2_snell\": {\n    \"by_res\": [");
    for (k, (n, s)) in b2_by_res.iter().enumerate() {
        if k > 0 { json.push(','); }
        json.push_str(&format!("{{\"res\":{},\"result\":{}}}", n, s));
    }
    json.push_str("],\n");
    json.push_str(&format!("    \"convergence_errors\": {},\n", fmt_vec(&b2_errs)));
    json.push_str(&format!("    \"observed_convergence_order_p\": {},\n", fmt_vec(&b2_orders)));
    json.push_str("    \"convergence_note\": \"p = log(e_coarse/e_fine)/log(2), pairs over resolutions in ascending order\"\n  },\n");
    json.push_str(&format!("  \"negative_controls\": {{\n    \"B1\": {},\n    \"NC3\": {},\n    \"NC4\": {}\n  }},\n", nc_b1, nc3, nc4));
    json.push_str(&format!("  \"negative_controls_all_triggered\": {}\n", all_nc_ok));
    json.push_str("}\n");

    if let Some(parent) = std::path::Path::new(&out).parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Err(e) = std::fs::write(&out, &json) {
        eprintln!("failed to write {}: {}", out, e);
        std::process::exit(2);
    }
    println!("wrote {}", out);
    println!("negative_controls_all_triggered={} (B1 {} triggered, NC3={}, NC4={})", all_nc_ok, nc1_count, nc3_ok, nc4_ok);
    if !all_nc_ok {
        eprintln!("FATAL: at least one mandatory negative control did not trigger as expected");
        std::process::exit(1);
    }
}
