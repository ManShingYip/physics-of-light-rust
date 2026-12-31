// Robustness check for the unified matrix: run every (env, formula) over several
// independent seeds and report pass rate + centroid/mass spread.
fn parse_f(s: &str, key: &str) -> f32 {
    let k = format!("\"{}\":", key);
    let i = s.find(&k).unwrap() + k.len();
    let rest = &s[i..];
    let end = rest.find(|c| c == ',' || c == '}').unwrap();
    rest[..end].parse().unwrap_or(f32::NAN)
}

fn main() {
    let steps: u32 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(1200);
    let nseeds: u64 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(8);
    let res: u32 = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(64);
    let envs = [5u32, 1, 3, 7];
    let names = ["corpuscular", "wave", "born", "guidance", "hforce"];
    let e = wave_engine::WaveEngine::new(res, res);
    for env in envs {
        println!("== env {} (steps={}, res={}) ==", env, steps, res);
        for fi in 0..5 {
            let mut passes = 0u64;
            let mut cmin = f32::MAX;
            let mut cmax = f32::MIN;
            let mut masses = Vec::new();
            for seed in 0..nseeds {
                let j = e.unity_probe_res(env, fi, steps, seed, res);
                let p = j.contains("\"pass\":true");
                if p {
                    passes += 1;
                }
                let c = parse_f(&j, "centroid");
                let m = parse_f(&j, "mass");
                if c < cmin { cmin = c; }
                if c > cmax { cmax = c; }
                masses.push(m);
            }
            let mmin = masses.iter().cloned().fold(f32::MAX, f32::min);
            let mmax = masses.iter().cloned().fold(f32::MIN, f32::max);
            println!(
                "  {:11} pass={}/{} centroid=[{:.4},{:.4}] mass=[{:.1},{:.1}]",
                names[fi], passes, nseeds, cmin, cmax, mmin, mmax
            );
        }
    }
}
