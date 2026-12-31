// Red-team probes on the unified matrix: seed stability, step-scale dependence,
// and whether guidance/hforce differ at all (they should be identical in source-free labs).
fn pf(s: &str, key: &str) -> f32 {
    let k = format!("\"{}\":", key);
    let i = s.find(&k).unwrap() + k.len();
    let rest = &s[i..];
    let end = rest.find(|c| c == ',' || c == '}').unwrap();
    rest[..end].parse().unwrap_or(f32::NAN)
}

fn main() {
    let e = wave_engine::WaveEngine::new(64, 64);
    let envs = [5u32, 1, 3];
    let names = ["corpuscular", "wave", "born", "guidance", "hforce"];
    let mode = std::env::args().nth(1).unwrap_or_else(|| "seeds".into());

    if mode == "seeds" {
        let n: u64 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(10);
        for env in envs {
            for fi in [3usize, 4] {
                let mut pass = 0u64;
                let mut cs = Vec::new();
                for seed in 0..n {
                    let j = e.unity_probe(env, fi, 1200, seed);
                    if j.contains("\"pass\":true") { pass += 1; }
                    cs.push(pf(&j, "centroid"));
                }
                let cmin = cs.iter().cloned().fold(f32::MAX, f32::min);
                let cmax = cs.iter().cloned().fold(f32::MIN, f32::max);
                println!("env {} {:9} seeds 0..{}: pass={}/{} centroid [{:.4},{:.4}]", env, names[fi], n, pass, n, cmin, cmax);
            }
        }
    } else if mode == "steps" {
        for steps in [300u32, 600, 900, 1200, 1500] {
            println!("== steps {} ==", steps);
            for env in envs {
                let mut line = format!("env {}:", env);
                for fi in 0..5 {
                    let j = e.unity_probe(env, fi, steps, 0);
                    let p = if j.contains("\"pass\":true") { 'P' } else { 'f' };
                    let c = pf(&j, "centroid");
                    let m = pf(&j, "mass");
                    line.push_str(&format!(" {}={}({:.3},{:.0})", names[fi], p, c, m));
                }
                println!("{}", line);
            }
        }
    } else if mode == "equal" {
        // Are guidance and hforce bit-identical in the source-free unity lab?
        for env in envs {
            for seed in 0..4u64 {
                let a = e.unity_probe(env, 3, 1200, seed);
                let b = e.unity_probe(env, 4, 1200, seed);
                let ca = pf(&a, "centroid"); let cb = pf(&b, "centroid");
                let ma = pf(&a, "mass"); let mb = pf(&b, "mass");
                println!("env {} seed {}: guid c={:.4} m={:.0} | hforce c={:.4} m={:.0} | dc={:.5}", env, seed, ca, ma, cb, mb, (ca-cb).abs());
            }
        }
    }
}
