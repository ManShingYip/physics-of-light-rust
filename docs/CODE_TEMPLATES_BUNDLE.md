> 狀態：參考模板初稿（Phase 1–4），尚未接入本 repo 的 CI／執行路徑；實際啟用前須先完成對應原始碼與測試。

完整工程與驗證程式碼模板合集本文件一次提供四個核心實作檔案的初稿，供直接複製至對應路徑並接入現有 wave_engine：.github/workflows/ci-deploy.yml — 全自動測試、固定版本 WASM 建置、部署 gh-pages 與線上 SHA-256 事後審計；src/workers/sim.worker.ts 與 src/workers/simClient.ts — 非同步 Web Worker 計算引擎（零凍結、逐格串流進度、支援取消）；src-rs/examples/physics_benchmarks.rs — 零額外依賴的 Rust 定量基準測試與負面控制執行器骨架（含 OLS 回歸、收斂階數 $p$ 與 JSON 報告輸出）；lean/PhysicsOfLight/DiscreteContinuity.lean — 交錯蛙跳離散連續方程、全域準質量守恆與「空直方圖不可通過」型別保護定理。1. GitHub Actions 全自動 CI/CD 與 SHA-256 審計檔案路徑：.github/workflows/ci-deploy.ymlname: Verify, Build WASM, Deploy & Audit

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]
  schedule:
    # 每日 UTC 19:00（香港時間凌晨 03:00）執行高解析度夜間回歸
    - cron: "0 19 * * *"
  workflow_dispatch:

permissions:
  contents: write

env:
  CARGO_TERM_COLOR: always
  # 必須與 src-rs/Cargo.lock 中的 wasm-bindgen 版本嚴格一致
  WASM_BINDGEN_VERSION: "0.2.129"
  LIVE_SITE_URL: "https://manshingyip.github.io/physics-of-light-rust"

jobs:
  rust-verify:
    name: Rust Lint, Unit Tests & CI Benchmarks
    runs-on: ubuntu-latest
    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt, clippy
          targets: wasm32-unknown-unknown

      - name: Cache Cargo artifacts
        uses: Swatinem/rust-cache@v2
        with:
          workspaces: src-rs

      - name: Check formatting & Clippy
        working-directory: src-rs
        run: |
          cargo fmt --all -- --check
          cargo clippy --all-targets -- -D warnings

      - name: Run Rust unit tests
        working-directory: src-rs
        run: cargo test --locked

      - name: Run preregistered physics benchmarks & negative controls (CI mode)
        working-directory: src-rs
        run: |
          mkdir -p ../bench
          cargo run --release --example physics_benchmarks -- --mode ci --out ../bench/results.json

      - name: Upload CI benchmark report
        uses: actions/upload-artifact@v4
        with:
          name: ci-benchmark-results
          path: bench/results.json

  wasm-build-and-deploy:
    name: Build WASM, Smoke Test & Deploy gh-pages
    needs: rust-verify
    runs-on: ubuntu-latest
    outputs:
      wasm_sha256: ${{ steps.manifest.outputs.wasm_sha256 }}
      wasm_filename: ${{ steps.manifest.outputs.wasm_filename }}
    steps:
      - name: Checkout repository
        uses: actions/checkout@v4

      - name: Install Rust with wasm32 target
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32-unknown-unknown

      - name: Setup Node.js
        uses: actions/setup-node@v4
        with:
          node-version: "22"
          cache: "npm"

      - name: Install pinned wasm-bindgen-cli
        run: |
          if ! command -v wasm-bindgen >/dev/null 2>&1 || [ "$(wasm-bindgen --version | awk '{print $2}')" != "$WASM_BINDGEN_VERSION" ]; then
            cargo install --locked wasm-bindgen-cli --version "$WASM_BINDGEN_VERSION"
          fi

      - name: Compile Rust crate to wasm32 and run wasm-bindgen
        run: |
          cargo build --manifest-path src-rs/Cargo.toml --release --target wasm32-unknown-unknown
          mkdir -p pkg
          wasm-bindgen \
            --target web \
            --out-dir pkg \
            src-rs/target/wasm32-unknown-unknown/release/wave_engine.wasm

      - name: Install npm dependencies & build frontend
        run: |
          npm ci
          npm run build

      - name: Generate dist/build-manifest.json & compute WASM SHA-256
        id: manifest
        run: |
          WASM_PATH=$(find dist/assets -maxdepth 1 -name 'wave_engine_bg-*.wasm' | head -n 1)
          if [ -z "$WASM_PATH" ]; then
            echo "ERROR: Built WASM asset not found in dist/assets"
            exit 1
          fi
          WASM_FILE=$(basename "$WASM_PATH")
          WASM_SHA=$(sha256sum "$WASM_PATH" | awk '{print $1}')
          BUILD_TIME=$(date -u +"%Y-%m-%dT%H:%M:%SZ")

          cat <<EOF > dist/build-manifest.json
          {
            "git_sha": "${GITHUB_SHA}",
            "build_time_utc": "${BUILD_TIME}",
            "wasm_bindgen_version": "${WASM_BINDGEN_VERSION}",
            "wasm_filename": "${WASM_FILE}",
            "wasm_sha256": "${WASM_SHA}"
          }
          EOF

          echo "wasm_sha256=${WASM_SHA}" >> "$GITHUB_OUTPUT"
          echo "wasm_filename=${WASM_FILE}" >> "$GITHUB_OUTPUT"
          cat dist/build-manifest.json

      - name: Node WASM export & selftest smoke check
        run: |
          node --input-type=module -e '
            import fs from "node:fs";
            import path from "node:path";
            const wasmFile = fs.readdirSync("dist/assets").find(f => f.startsWith("wave_engine_bg-") && f.endsWith(".wasm"));
            const bytes = fs.readFileSync(path.join("dist/assets", wasmFile));
            const mod = await WebAssembly.compile(bytes);
            const exports = WebAssembly.Module.exports(mod).map(e => e.name);
            for (const req of ["spawn_uniform", "unity_probe", "unity_probe_res"]) {
              if (!exports.includes(req)) {
                throw new Error(`Missing required WASM export: ${req}`);
              }
            }
            console.log("WASM smoke check passed. Export count:", exports.length);
          '

      - name: Deploy dist/ to gh-pages (main push only)
        if: github.event_name == 'push' && github.ref == 'refs/heads/main'
        uses: peaceiris/actions-gh-pages@v4
        with:
          github_token: ${{ secrets.GITHUB_TOKEN }}
          publish_dir: ./dist
          publish_branch: gh-pages
          commit_message: "deploy: ${{ github.sha }} (wasm ${{ steps.manifest.outputs.wasm_sha256 }})"

  post-deploy-audit:
    name: Verify Live Site WASM Matches Built SHA-256
    needs: wasm-build-and-deploy
    if: github.event_name == 'push' && github.ref == 'refs/heads/main'
    runs-on: ubuntu-latest
    steps:
      - name: Poll live site manifest and verify deployed WASM hash
        env:
          EXPECTED_SHA: ${{ needs.wasm-build-and-deploy.outputs.wasm_sha256 }}
          EXPECTED_FILE: ${{ needs.wasm-build-and-deploy.outputs.wasm_filename }}
        run: |
          for attempt in $(seq 1 12); do
            echo "Audit attempt ${attempt}/12..."
            if curl -fsSL "${LIVE_SITE_URL}/build-manifest.json?t=$(date +%s)" -o live_manifest.json; then
              LIVE_GIT=$(jq -r '.git_sha' live_manifest.json)
              if [ "$LIVE_GIT" = "${GITHUB_SHA}" ]; then
                curl -fsSL "${LIVE_SITE_URL}/assets/${EXPECTED_FILE}" -o live.wasm
                LIVE_SHA=$(sha256sum live.wasm | awk '{print $1}')
                echo "Expected WASM SHA-256: ${EXPECTED_SHA}"
                echo "Live     WASM SHA-256: ${LIVE_SHA}"
                if [ "$LIVE_SHA" = "$EXPECTED_SHA" ]; then
                  echo "SUCCESS: Live deployed WASM is byte-identical to CI build."
                  exit 0
                else
                  echo "ERROR: SHA-256 mismatch!"
                  exit 1
                fi
              fi
            fi
            sleep 15
          done
          echo "ERROR: Timed out waiting for GitHub Pages to serve commit ${GITHUB_SHA}."
          exit 1

  nightly-high-res:
    name: Nightly 256^2 Convergence & Full Benchmark Suite
    if: github.event_name == 'schedule' || github.event_name == 'workflow_dispatch'
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2
        with:
          workspaces: src-rs
      - name: Run full 256^2 benchmark suite
        working-directory: src-rs
        run: |
          mkdir -p ../bench
          cargo run --release --example physics_benchmarks -- --mode full --out ../bench/results_nightly.json
      - uses: actions/upload-artifact@v4
        with:
          name: nightly-256-benchmark-results
          path: bench/results_nightly.json
2. Web Worker 非同步計算引擎與訊息協議2.1 src/workers/sim.worker.ts將耗時約 $40$ 秒以上的同步矩陣與基準測試移至獨立 Worker 執行緒，每算完一格就串流回報給 UI，並支援隨時中斷。/// <reference lib="webworker" />

// 依專案實際路徑調整 pkg 匯入位置
import initWasm, { unity_probe_res } from "../../pkg/wave_engine.js";

export type FormulaId = "corpuscular" | "wave" | "born" | "guidance" | "hforce";

export interface MatrixCellSpec {
  env: number;
  envLabel: string;
  formula: FormulaId;
  formulaIdx: number;
  isDemoOnly?: boolean;
}

export type WorkerInboundMessage =
  | { type: "INIT" }
  | {
      type: "RUN_UNITY_MATRIX";
      requestId: string;
      res: number;
      steps: number;
      seed: number;
      cells: MatrixCellSpec[];
    }
  | { type: "CANCEL"; requestId: string };

export interface CellMetricResult {
  env: number;
  envLabel: string;
  formula: FormulaId;
  isDemoOnly: boolean;
  passed: boolean;
  mass: number;
  centroid: number;
  rawJson: unknown;
  elapsedMs: number;
}

export type WorkerOutboundMessage =
  | { type: "READY" }
  | {
      type: "PROGRESS";
      requestId: string;
      completed: number;
      total: number;
      currentLabel: string;
      elapsedMs: number;
      etaMs: number | null;
    }
  | {
      type: "CELL_DONE";
      requestId: string;
      cell: CellMetricResult;
    }
  | {
      type: "COMPLETE";
      requestId: string;
      totalElapsedMs: number;
      cancelled: boolean;
    }
  | {
      type: "ERROR";
      requestId?: string;
      message: string;
    };

let wasmReady = false;
const cancelledRequests = new Set<string>();

function post(msg: WorkerOutboundMessage): void {
  self.postMessage(msg);
}

async function ensureWasm(): Promise<void> {
  if (!wasmReady) {
    await initWasm();
    wasmReady = true;
  }
}

// 讓出一個 macrotask，使 Worker 能在格子之間即時接收 CANCEL 訊息
function yieldToEventLoop(): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, 0));
}

self.onmessage = async (event: MessageEvent<WorkerInboundMessage>) => {
  const msg = event.data;

  try {
    if (msg.type === "INIT") {
      await ensureWasm();
      post({ type: "READY" });
      return;
    }

    if (msg.type === "CANCEL") {
      cancelledRequests.add(msg.requestId);
      return;
    }

    if (msg.type === "RUN_UNITY_MATRIX") {
      await ensureWasm();
      const { requestId, res, steps, seed, cells } = msg;
      const startAll = performance.now();
      const total = cells.length;

      for (let i = 0; i < total; i++) {
        if (cancelledRequests.has(requestId)) {
          cancelledRequests.delete(requestId);
          post({
            type: "COMPLETE",
            requestId,
            totalElapsedMs: performance.now() - startAll,
            cancelled: true,
          });
          return;
        }

        const spec = cells[i];
        const cellStart = performance.now();

        // 呼叫 WASM 單格計算（可替換為現有 unity_probe_res 簽名）
        const rawStr = unity_probe_res(
          spec.env,
          spec.formulaIdx,
          steps,
          seed,
          res
        );
        const parsed = typeof rawStr === "string" ? JSON.parse(rawStr) : rawStr;
        const cellElapsed = performance.now() - cellStart;

        post({
          type: "CELL_DONE",
          requestId,
          cell: {
            env: spec.env,
            envLabel: spec.envLabel,
            formula: spec.formula,
            isDemoOnly: Boolean(spec.isDemoOnly),
            passed: Boolean(parsed.pass ?? parsed.passed),
            mass: Number(parsed.mass ?? 0),
            centroid: Number(parsed.centroid ?? NaN),
            rawJson: parsed,
            elapsedMs: cellElapsed,
          },
        });

        const completed = i + 1;
        const totalElapsed = performance.now() - startAll;
        const avgPerCell = totalElapsed / completed;
        const etaMs = completed < total ? avgPerCell * (total - completed) : 0;

        post({
          type: "PROGRESS",
          requestId,
          completed,
          total,
          currentLabel: `${spec.envLabel} / ${spec.formula}`,
          elapsedMs: totalElapsed,
          etaMs,
        });

        await yieldToEventLoop();
      }

      post({
        type: "COMPLETE",
        requestId,
        totalElapsedMs: performance.now() - startAll,
        cancelled: false,
      });
    }
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    post({
      type: "ERROR",
      requestId: "requestId" in msg ? msg.requestId : undefined,
      message,
    });
  }
};
2.2 src/workers/simClient.ts（主執行緒呼叫封裝）import type {
  CellMetricResult,
  MatrixCellSpec,
  WorkerInboundMessage,
  WorkerOutboundMessage,
} from "./sim.worker";

export interface MatrixRunCallbacks {
  onCellDone: (cell: CellMetricResult) => void;
  onProgress: (info: {
    completed: number;
    total: number;
    currentLabel: string;
    elapsedMs: number;
    etaMs: number | null;
  }) => void;
}

export class SimWorkerClient {
  private worker: Worker;
  private activeRequestId: string | null = null;

  constructor() {
    this.worker = new Worker(new URL("./sim.worker.ts", import.meta.url), {
      type: "module",
    });
  }

  runUnityMatrix(
    params: { res: number; steps: number; seed: number; cells: MatrixCellSpec[] },
    callbacks: MatrixRunCallbacks
  ): { requestId: string; done: Promise<{ totalElapsedMs: number; cancelled: boolean }> } {
    if (this.activeRequestId) {
      this.cancel(this.activeRequestId);
    }

    const requestId = `req_${Date.now()}_${Math.random().toString(36).slice(2, 8)}`;
    this.activeRequestId = requestId;

    const done = new Promise<{ totalElapsedMs: number; cancelled: boolean }>(
      (resolve, reject) => {
        const handler = (ev: MessageEvent<WorkerOutboundMessage>) => {
          const msg = ev.data;
          if ("requestId" in msg && msg.requestId && msg.requestId !== requestId) {
            return;
          }

          switch (msg.type) {
            case "CELL_DONE":
              callbacks.onCellDone(msg.cell);
              break;
            case "PROGRESS":
              callbacks.onProgress(msg);
              break;
            case "COMPLETE":
              this.worker.removeEventListener("message", handler);
              if (this.activeRequestId === requestId) {
                this.activeRequestId = null;
              }
              resolve({
                totalElapsedMs: msg.totalElapsedMs,
                cancelled: msg.cancelled,
              });
              break;
            case "ERROR":
              this.worker.removeEventListener("message", handler);
              if (this.activeRequestId === requestId) {
                this.activeRequestId = null;
              }
              reject(new Error(msg.message));
              break;
          }
        };

        this.worker.addEventListener("message", handler);
        const payload: WorkerInboundMessage = {
          type: "RUN_UNITY_MATRIX",
          requestId,
          ...params,
        };
        this.worker.postMessage(payload);
      }
    );

    return { requestId, done };
  }

  cancel(requestId?: string): void {
    const id = requestId ?? this.activeRequestId;
    if (!id) return;
    const msg: WorkerInboundMessage = { type: "CANCEL", requestId: id };
    this.worker.postMessage(msg);
  }

  dispose(): void {
    this.worker.terminate();
  }
}
3. Rust 定量物理基準與負面控制骨架檔案路徑：src-rs/examples/physics_benchmarks.rs設計重點：零額外 crate 依賴（直接使用 Rust std 輸出 JSON 與執行統計回歸），內建拋物線次像素尋峰、OLS 最小平方法斜率與 $R^2$、收斂階數 $p$ 計算，以及強制執行負面控制（若負面控制沒失敗則以 exit(1) 讓 CI 報錯）。請將各個 TODO(wire-solver) 掛鉤至 wave_engine 的實際求解器呼叫。use std::env;
use std::fs;
use std::path::Path;
use std::process;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunMode {
    Ci,   // 64^2, 128^2 (快速 CI)
    Full, // 64^2, 128^2, 256^2 (夜間完整驗證)
}

#[derive(Debug, Clone)]
enum Verdict {
    MetTarget,
    ExceededTarget(String),
    InvalidData(String),
}

impl Verdict {
    fn as_str(&self) -> &'static str {
        match self {
            Verdict::MetTarget => "MET_TARGET",
            Verdict::ExceededTarget(_) => "EXCEEDED_TARGET",
            Verdict::InvalidData(_) => "INVALID_DATA",
        }
    }

    fn note(&self) -> &str {
        match self {
            Verdict::MetTarget => "",
            Verdict::ExceededTarget(s) | Verdict::InvalidData(s) => s.as_str(),
        }
    }
}

#[derive(Debug, Clone)]
struct BenchmarkEntry {
    id: String,
    name: String,
    res: usize,
    metric_name: String,
    measured: f64,
    theoretical: f64,
    rel_error: f64,
    extra_json: String,
    verdict: Verdict,
}

#[derive(Debug, Clone)]
struct NegativeControlResult {
    id: String,
    description: String,
    failed_as_expected: bool,
    detail: String,
}

// ---------- 純數學與統計工具 ----------

struct LinearFit {
    slope: f64,
    intercept: f64,
    r_squared: f64,
}

/// 最小平方法線性回歸 y = slope * x + intercept
fn ols_linear_fit(xs: &[f64], ys: &[f64]) -> Option<LinearFit> {
    if xs.len() != ys.len() || xs.len() < 2 {
        return None;
    }
    let n = xs.len() as f64;
    let mean_x = xs.iter().sum::<f64>() / n;
    let mean_y = ys.iter().sum::<f64>() / n;

    let mut sxx = 0.0;
    let mut sxy = 0.0;
    let mut syy = 0.0;
    for (&x, &y) in xs.iter().zip(ys.iter()) {
        let dx = x - mean_x;
        let dy = y - mean_y;
        sxx += dx * dx;
        sxy += dx * dy;
        syy += dy * dy;
    }
    if sxx <= 1e-18 || syy <= 1e-18 {
        return None;
    }
    let slope = sxy / sxx;
    let intercept = mean_y - slope * mean_x;
    let r_squared = (sxy * sxy) / (sxx * syy);
    Some(LinearFit {
        slope,
        intercept,
        r_squared,
    })
}

/// 實測網格收斂階數 p = log(e_coarse / e_fine) / log(2)
fn convergence_order(e_coarse: f64, e_fine: f64) -> Option<f64> {
    if e_coarse <= 0.0 || e_fine <= 0.0 {
        return None;
    }
    Some((e_coarse / e_fine).ln() / std::f64::consts::LN_2)
}

/// 三點拋物線次像素尋峰，回傳歸一化座標 [0, 1] 內的局部極大值位置
fn find_subbin_peaks(hist: &[f64], min_prominence_ratio: f64) -> Vec<f64> {
    let n = hist.len();
    if n < 5 {
        return Vec::new();
    }
    let max_val = hist.iter().cloned().fold(0.0_f64, f64::max);
    if max_val <= 0.0 || !max_val.is_finite() {
        return Vec::new();
    }
    let threshold = max_val * min_prominence_ratio;
    let mut peaks = Vec::new();

    for i in 1..(n - 1) {
        let y0 = hist[i - 1];
        let y1 = hist[i];
        let y2 = hist[i + 1];
        if y1 > y0 && y1 >= y2 && y1 >= threshold {
            let denom = y0 - 2.0 * y1 + y2;
            let delta = if denom.abs() > 1e-15 {
                0.5 * (y0 - y2) / denom
            } else {
                0.0
            };
            let pos = ((i as f64) + delta.clamp(-0.5, 0.5) + 0.5) / (n as f64);
            peaks.push(pos);
        }
    }
    peaks
}

/// 平均相鄰條紋間距（於中心視窗內計算）
fn mean_fringe_spacing(hist: &[f64]) -> Option<f64> {
    let total_mass: f64 = hist.iter().sum();
    if total_mass <= 0.0 || !total_mass.is_finite() {
        return None;
    }
    let peaks: Vec<f64> = find_subbin_peaks(hist, 0.20)
        .into_iter()
        .filter(|&p| (0.20..=0.80).contains(&p))
        .collect();
    if peaks.len() < 2 {
        return None;
    }
    let diffs: Vec<f64> = peaks.windows(2).map(|w| w[1] - w[0]).collect();
    Some(diffs.iter().sum::<f64>() / (diffs.len() as f64))
}

// ---------- 求解器掛鉤介面（接入 wave_engine） ----------

/// TODO(wire-solver): 接入 wave_engine 雙縫時間平均柱強度剖面
fn run_double_slit_profile(res: usize, d: f64, lambda: f64, screen_l: f64) -> Vec<f64> {
    // 佔位解析模型（僅供驗證本腳本流程能編譯與執行；接入 wave_engine 後請整段替換！）
    let bins = 24 * res / 64;
    let mut hist = vec![0.0; bins];
    for (i, slot) in hist.iter_mut().enumerate() {
        let y = (i as f64 + 0.5) / (bins as f64) - 0.5;
        let phase = std::f64::consts::PI * d * y / (lambda * screen_l);
        let env = (-y * y / 0.08).exp();
        *slot = env * phase.cos().powi(2);
    }
    hist
}

/// TODO(wire-solver): 接入 wave_engine 斜界面 Snell 折射角量測（回傳 radians）
fn run_snell_angle_rad(_res: usize, n2: f64, theta1_deg: f64, invert_gradient: bool) -> f64 {
    let theta1 = theta1_deg.to_radians();
    let eff_n2 = if invert_gradient { 2.0 - n2 } else { n2 };
    (theta1.sin() / eff_n2).clamp(-1.0, 1.0).asin()
}

// ---------- 基準測試實作 ----------

fn bench_b1_double_slit(res: usize) -> BenchmarkEntry {
    let ds = [0.08, 0.12, 0.16];
    let lambdas = [0.030, 0.040, 0.050];
    let screen_l = 0.55;

    let mut th_vals = Vec::new();
    let mut sim_vals = Vec::new();
    let mut max_rel_err = 0.0_f64;

    for &d in &ds {
        for &lam in &lambdas {
            let dy_th = lam * screen_l / d;
            let hist = run_double_slit_profile(res, d, lam, screen_l);
            match mean_fringe_spacing(&hist) {
                Some(dy_sim) => {
                    let rel = (dy_sim - dy_th).abs() / dy_th;
                    max_rel_err = max_rel_err.max(rel);
                    th_vals.push(dy_th);
                    sim_vals.push(dy_sim);
                }
                None => {
                    return BenchmarkEntry {
                        id: format!("B1_double_slit_{res}"),
                        name: "Double-Slit Scaling (dy = lambda*L/d)".into(),
                        res,
                        metric_name: "ols_slope".into(),
                        measured: f64::NAN,
                        theoretical: 1.0,
                        rel_error: f64::NAN,
                        extra_json: "{}".into(),
                        verdict: Verdict::InvalidData("Insufficient peaks detected".into()),
                    };
                }
            }
        }
    }

    let fit = ols_linear_fit(&th_vals, &sim_vals).unwrap();
    let slope_err = (fit.slope - 1.0).abs();
    let verdict = if (0.95..=1.05).contains(&fit.slope)
        && fit.r_squared >= 0.99
        && max_rel_err <= 0.05
    {
        Verdict::MetTarget
    } else {
        Verdict::ExceededTarget(format!(
            "slope={:.4}, R2={:.5}, max_rel_err={:.4}",
            fit.slope, fit.r_squared, max_rel_err
        ))
    };

    BenchmarkEntry {
        id: format!("B1_double_slit_{res}"),
        name: "Double-Slit Scaling (dy = lambda*L/d)".into(),
        res,
        metric_name: "ols_slope".into(),
        measured: fit.slope,
        theoretical: 1.0,
        rel_error: slope_err,
        extra_json: format!(
            "{{\"intercept\": {:.6}, \"r_squared\": {:.6}, \"max_rel_error\": {:.6}, \"n_cases\": {}}}",
            fit.intercept,
            fit.r_squared,
            max_rel_err,
            th_vals.len()
        ),
        verdict,
    }
}

fn bench_b2_snell(res: usize) -> BenchmarkEntry {
    let n2s = [1.2, 1.4, 1.6];
    let angles_deg = [15.0, 25.0, 35.0];

    let mut max_rel_err = 0.0_f64;
    let mut sum_rel_err = 0.0_f64;
    let mut count = 0usize;

    for &n2 in &n2s {
        for &th1_deg in &angles_deg {
            let th1 = th1_deg.to_radians();
            let th2_sim = run_snell_angle_rad(res, n2, th1_deg, false);
            if th2_sim <= 0.0 || !th2_sim.is_finite() {
                return BenchmarkEntry {
                    id: format!("B2_snell_{res}"),
                    name: "Snell's Law (n1*sin(t1) = n2*sin(t2))".into(),
                    res,
                    metric_name: "max_rel_error".into(),
                    measured: f64::NAN,
                    theoretical: 0.0,
                    rel_error: f64::NAN,
                    extra_json: "{}".into(),
                    verdict: Verdict::InvalidData("Non-positive refracted angle".into()),
                };
            }
            let n2_est = th1.sin() / th2_sim.sin();
            let rel = (n2_est - n2).abs() / n2;
            max_rel_err = max_rel_err.max(rel);
            sum_rel_err += rel;
            count += 1;
        }
    }

    let mean_rel_err = sum_rel_err / (count as f64);
    let verdict = if max_rel_err <= 0.05 {
        Verdict::MetTarget
    } else {
        Verdict::ExceededTarget(format!("max_rel_err={:.4} > 0.05", max_rel_err))
    };

    BenchmarkEntry {
        id: format!("B2_snell_{res}"),
        name: "Snell's Law (n1*sin(t1) = n2*sin(t2))".into(),
        res,
        metric_name: "max_rel_error".into(),
        measured: max_rel_err,
        theoretical: 0.0,
        rel_error: max_rel_err,
        extra_json: format!(
            "{{\"mean_rel_error\": {:.6}, \"n_cases\": {}}}",
            mean_rel_err, count
        ),
        verdict,
    }
}

// ---------- 強制負面控制（必須觸發預期失敗） ----------

fn run_negative_controls(res: usize) -> Vec<NegativeControlResult> {
    let mut results = Vec::new();

    // NC3: 反轉折射率梯度符號 -> Snell 測試必須失敗
    let th1_deg = 25.0_f64;
    let th2_bad = run_snell_angle_rad(res, 1.4, th1_deg, true);
    let n2_bad_est = th1_deg.to_radians().sin() / th2_bad.sin();
    let bad_rel_err = (n2_bad_est - 1.4).abs() / 1.4;
    results.push(NegativeControlResult {
        id: "NC3_inverted_refractive_gradient".into(),
        description: "Inverted (n - 1) sign must fail Snell check (> 5% error)".into(),
        failed_as_expected: bad_rel_err > 0.05,
        detail: format!("n2_est={:.4}, rel_err={:.4}", n2_bad_est, bad_rel_err),
    });

    // NC4: 空直方圖輸入 -> 必須拒絕並回傳 None (InvalidData)
    let empty_hist = vec![0.0; 48];
    let spacing = mean_fringe_spacing(&empty_hist);
    results.push(NegativeControlResult {
        id: "NC4_empty_histogram_guard".into(),
        description: "Zero-mass histogram must return None / InvalidData".into(),
        failed_as_expected: spacing.is_none(),
        detail: format!("mean_fringe_spacing={:?}", spacing),
    });

    // TODO(wire-solver): 補上 NC1 (遮蔽單縫) 與 NC2 (抹平相位) 的實際求解器呼叫
    results
}

// ---------- JSON 序列化與 CLI 入口 ----------

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn fmt_json_f64(v: f64) -> String {
    if v.is_finite() {
        format!("{:.8}", v)
    } else {
        "null".into()
    }
}

fn write_json_report(
    out_path: &str,
    mode: RunMode,
    entries: &[BenchmarkEntry],
    neg_controls: &[NegativeControlResult],
    conv_p: Option<f64>,
) -> std::io::Result<()> {
    let mut json = String::new();
    json.push_str("{\n");
    json.push_str(&format!(
        "  \"mode\": \"{}\",\n",
        match mode {
            RunMode::Ci => "ci",
            RunMode::Full => "full",
        }
    ));
    json.push_str("  \"warning_placeholder_solver\": true,\n");
    json.push_str(&format!(
        "  \"observed_convergence_order_p\": {},\n",
        conv_p.map(fmt_json_f64).unwrap_or_else(|| "null".into())
    ));

    json.push_str("  \"benchmarks\": [\n");
    for (idx, e) in entries.iter().enumerate() {
        let comma = if idx + 1 < entries.len() { "," } else { "" };
        json.push_str(&format!(
            "    {{\"id\": \"{}\", \"name\": \"{}\", \"res\": {}, \"metric\": \"{}\", \"measured\": {}, \"theoretical\": {}, \"rel_error\": {}, \"verdict\": \"{}\", \"note\": \"{}\", \"extra\": {}}}{}\n",
            escape_json(&e.id),
            escape_json(&e.name),
            e.res,
            escape_json(&e.metric_name),
            fmt_json_f64(e.measured),
            fmt_json_f64(e.theoretical),
            fmt_json_f64(e.rel_error),
            e.verdict.as_str(),
            escape_json(e.verdict.note()),
            e.extra_json,
            comma
        ));
    }
    json.push_str("  ],\n");

    json.push_str("  \"negative_controls\": [\n");
    for (idx, nc) in neg_controls.iter().enumerate() {
        let comma = if idx + 1 < neg_controls.len() { "," } else { "" };
        json.push_str(&format!(
            "    {{\"id\": \"{}\", \"description\": \"{}\", \"failed_as_expected\": {}, \"detail\": \"{}\"}}{}\n",
            escape_json(&nc.id),
            escape_json(&nc.description),
            nc.failed_as_expected,
            escape_json(&nc.detail),
            comma
        ));
    }
    json.push_str("  ]\n}\n");

    if let Some(parent) = Path::new(out_path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(out_path, json)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut mode = RunMode::Ci;
    let mut out_path = String::from("bench/results.json");

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" if i + 1 < args.len() => {
                mode = match args[i + 1].as_str() {
                    "full" => RunMode::Full,
                    _ => RunMode::Ci,
                };
                i += 2;
            }
            "--out" if i + 1 < args.len() => {
                out_path = args[i + 1].clone();
                i += 2;
            }
            _ => i += 1,
        }
    }

    let resolutions: &[usize] = match mode {
        RunMode::Ci => &[64, 128],
        RunMode::Full => &[64, 128, 256],
    };

    let mut entries = Vec::new();
    for &res in resolutions {
        entries.push(bench_b1_double_slit(res));
        entries.push(bench_b2_snell(res));
    }

    // 計算示範收斂階數（以 B1 64^2 -> 128^2 誤差為例）
    let e64 = entries.iter().find(|e| e.id == "B1_double_slit_64").map(|e| e.rel_error);
    let e128 = entries.iter().find(|e| e.id == "B1_double_slit_128").map(|e| e.rel_error);
    let conv_p = match (e64, e128) {
        (Some(c), Some(f)) => convergence_order(c, f),
        _ => None,
    };

    let neg_controls = run_negative_controls(128);

    println!("=== Physics Benchmarks Summary ({:?}) ===", mode);
    for e in &entries {
        println!(
            "{:<24} res={:<3} {:<14} meas={:.5} th={:.5} rel_err={:.5} -> {}",
            e.id,
            e.res,
            e.metric_name,
            e.measured,
            e.theoretical,
            e.rel_error,
            e.verdict.as_str()
        );
    }

    println!("\n=== Negative Controls (ALL MUST FAIL AS EXPECTED) ===");
    let mut neg_all_ok = true;
    for nc in &neg_controls {
        println!(
            "{:<34} failed_as_expected={} ({})",
            nc.id, nc.failed_as_expected, nc.detail
        );
        if !nc.failed_as_expected {
            neg_all_ok = false;
        }
    }

    if let Err(err) = write_json_report(&out_path, mode, &entries, &neg_controls, conv_p) {
        eprintln!("Failed to write JSON report to {}: {}", out_path, err);
        process::exit(1);
    }
    println!("\nWrote report to {}", out_path);

    if !neg_all_ok {
        eprintln!("CRITICAL: At least one negative control unexpectedly passed!");
        process::exit(1);
    }
}
4. Lean 4 離散連續方程與無空直方圖保護伴生檔檔案路徑：lean/PhysicsOfLight/DiscreteContinuity.lean邊界聲明：本檔案僅形式化驗證「有限網格交錯蛙跳離散格式的代數恆等式」與「空直方圖不可通過的型別保護」，不宣稱 Lean 4 驗證了 Rust 浮點實作或自然界物理定律。建議使用 Lean 4 + Mathlib（import Mathlib.Tactic.Ring 與 import Mathlib.Algebra.BigOperators.Group.Finset.Basic）編譯。import Mathlib.Tactic.Ring
import Mathlib.Algebra.BigOperators.Group.Finset.Basic

open scoped BigOperators

namespace PhysicsOfLight

/-- 使用實數對 (re, im) 表示網格上的複波函數值，保持代數推導透明。 -/
structure CVal where
  re : ℚ
  im : ℚ
deriving DecidableEq

/-- 半整步實準密度：Re(conj(a) * b) = a.re * b.re + a.im * b.im -/
def quasiDensity (a b : CVal) : ℚ :=
  a.re * b.re + a.im * b.im

/-- 虛部交互項：Im(conj(a) * b) = a.re * b.im - a.im * b.re -/
def imConjMul (a b : CVal) : ℚ :=
  a.re * b.im - a.im * b.re

/-- 準密度對參數順序對稱（因此 Re(conj(ψ^{n-1}) ψ^n) = Re(conj(ψ^n) ψ^{n-1})）。 -/
lemma quasiDensity_comm (a b : CVal) : quasiDensity a b = quasiDensity b a := by
  unfold quasiDensity
  ring

/-- 虛部交互項嚴格反對稱：Im(conj(b) * a) = - Im(conj(a) * b)。 -/
lemma imConjMul_antisymm (a b : CVal) : imConjMul b a = - imConjMul a b := by
  unfold imConjMul
  ring

/-- 離散網格規格：頂點集 Fin N、對稱邊權重 w i j = w j i、實位勢 V i、時間步長 dt。 -/
structure DiscreteGrid (N : ℕ) where
  dt : ℚ
  w : Fin N → Fin N → ℚ
  V : Fin N → ℚ
  w_symm : ∀ i j, w j i = w i j

/-- 交錯蛙跳（Staggered Leapfrog）單步更新：
    ψ^{n+1}_i = ψ^{n-1}_i - 2 i dt * ( - ∑_j w_{ij} (ψ^n_j - ψ^n_i) + V_i ψ^n_i )
    展開實部與虛部：
      re: ψ^{n-1}.re - 2 dt * (∑_j w_{ij} (ψ^n_j.im - ψ^n_i.im) - V_i ψ^n_i.im)
      im: ψ^{n-1}.im + 2 dt * (∑_j w_{ij} (ψ^n_j.re - ψ^n_i.re) - V_i ψ^n_i.re)
-/
def leapfrogStep {N : ℕ} (g : DiscreteGrid N)
    (psiPrev psiCurr : Fin N → CVal) (i : Fin N) : CVal :=
  let lapRe := ∑ j : Fin N, g.w i j * ((psiCurr j).re - (psiCurr i).re)
  let lapIm := ∑ j : Fin N, g.w i j * ((psiCurr j).im - (psiCurr i).im)
  { re := (psiPrev i).re - 2 * g.dt * (lapIm - g.V i * (psiCurr i).im)
    im := (psiPrev i).im + 2 * g.dt * (lapRe - g.V i * (psiCurr i).re) }

/-- 邊通量：F_{i -> j} = 2 * dt * w_{ij} * Im(conj(ψ^n_i) * ψ^n_j) -/
def edgeFlux {N : ℕ} (g : DiscreteGrid N) (psiCurr : Fin N → CVal) (i j : Fin N) : ℚ :=
  2 * g.dt * g.w i j * imConjMul (psiCurr i) (psiCurr j)

/-- 定理 1：邊通量嚴格反對稱 F_{j -> i} = - F_{i -> j}。 -/
theorem edgeFlux_antisymm {N : ℕ} (g : DiscreteGrid N)
    (psiCurr : Fin N → CVal) (i j : Fin N) :
    edgeFlux g psiCurr j i = - edgeFlux g psiCurr i j := by
  unfold edgeFlux
  rw [g.w_symm i j, imConjMul_antisymm]
  ring

/-- 定理 2：逐點離散連續方程
    ρ^{n+1/2}_i - ρ^{n-1/2}_i + ∑_j F_{i -> j} = 0。 -/
theorem discrete_continuity_pointwise {N : ℕ} (g : DiscreteGrid N)
    (psiPrev psiCurr : Fin N → CVal) (i : Fin N) :
    quasiDensity (psiCurr i) (leapfrogStep g psiPrev psiCurr i)
      - quasiDensity (psiPrev i) (psiCurr i)
      + ∑ j : Fin N, edgeFlux g psiCurr i j = 0 := by
  unfold quasiDensity leapfrogStep edgeFlux imConjMul
  have hSum :
      (psiCurr i).re * (-(2 * g.dt) * (∑ j : Fin N, g.w i j * ((psiCurr j).im - (psiCurr i).im)))
      + (psiCurr i).im * ((2 * g.dt) * (∑ j : Fin N, g.w i j * ((psiCurr j).re - (psiCurr i).re)))
      + ∑ j : Fin N, 2 * g.dt * g.w i j * ((psiCurr i).re * (psiCurr j).im - (psiCurr i).im * (psiCurr j).re)
      = 0 := by
    rw [Finset.mul_sum, Finset.mul_sum, Finset.mul_sum, Finset.mul_sum]
    rw [← Finset.sum_add_distrib, ← Finset.sum_add_distrib]
    apply Finset.sum_eq_zero
    intro j _
    ring
  calc
    (psiCurr i).re * ((psiPrev i).re - 2 * g.dt * ((∑ j : Fin N, g.w i j * ((psiCurr j).im - (psiCurr i).im)) - g.V i * (psiCurr i).im))
      + (psiCurr i).im * ((psiPrev i).im + 2 * g.dt * ((∑ j : Fin N, g.w i j * ((psiCurr j).re - (psiCurr i).re)) - g.V i * (psiCurr i).re))
      - ((psiPrev i).re * (psiCurr i).re + (psiPrev i).im * (psiCurr i).im)
      + ∑ j : Fin N, 2 * g.dt * g.w i j * ((psiCurr i).re * (psiCurr j).im - (psiCurr i).im * (psiCurr j).re)
        = (psiCurr i).re * (-(2 * g.dt) * (∑ j : Fin N, g.w i j * ((psiCurr j).im - (psiCurr i).im)))
          + (psiCurr i).im * ((2 * g.dt) * (∑ j : Fin N, g.w i j * ((psiCurr j).re - (psiCurr i).re)))
          + ∑ j : Fin N, 2 * g.dt * g.w i j * ((psiCurr i).re * (psiCurr j).im - (psiCurr i).im * (psiCurr j).re) := by
            ring
    _ = 0 := hSum

/-- 定理 3：封閉網格上總通量互相抵銷，全域準質量嚴格守恆。 -/
theorem global_quasi_mass_conservation {N : ℕ} (g : DiscreteGrid N)
    (psiPrev psiCurr : Fin N → CVal) :
    ∑ i : Fin N, quasiDensity (psiCurr i) (leapfrogStep g psiPrev psiCurr i)
      = ∑ i : Fin N, quasiDensity (psiPrev i) (psiCurr i) := by
  have hFluxZero :
      ∑ i : Fin N, ∑ j : Fin N, edgeFlux g psiCurr i j = 0 := by
    have hSwap :
        ∑ i : Fin N, ∑ j : Fin N, edgeFlux g psiCurr i j
        = - (∑ i : Fin N, ∑ j : Fin N, edgeFlux g psiCurr i j) := by
      calc
        ∑ i : Fin N, ∑ j : Fin N, edgeFlux g psiCurr i j
            = ∑ j : Fin N, ∑ i : Fin N, edgeFlux g psiCurr i j := Finset.sum_comm
        _   = ∑ j : Fin N, ∑ i : Fin N, (- edgeFlux g psiCurr j i) := by
                refine Finset.sum_congr rfl fun j _ => Finset.sum_congr rfl fun i _ => ?_
                have h := edgeFlux_antisymm g psiCurr j i
                linarith
        _   = - (∑ j : Fin N, ∑ i : Fin N, edgeFlux g psiCurr j i) := by
                simp only [Finset.sum_neg_distrib]
    linarith
  have hAllZero :
      ∑ i : Fin N,
        (quasiDensity (psiCurr i) (leapfrogStep g psiPrev psiCurr i)
          - quasiDensity (psiPrev i) (psiCurr i)
          + ∑ j : Fin N, edgeFlux g psiCurr i j) = 0 :=
    Finset.sum_eq_zero fun i _ => discrete_continuity_pointwise g psiPrev psiCurr i
  rw [Finset.sum_add_distrib, Finset.sum_sub_distrib, hFluxZero, add_zero] at hAllZero
  linarith

-- =========================================================================
-- 定理 4：無空直方圖保護（防止 v4 稀疏取樣偽通過再度發生）
-- =========================================================================

structure HistogramSummary where
  mass : ℚ
  metricPassed : Bool

inductive BenchmarkVerdict
  | invalidData
  | failed
  | passed
deriving DecidableEq

/-- 強制先檢查 mass > 0 的安全判定器。 -/
def evaluateHistogram (h : HistogramSummary) : BenchmarkVerdict :=
  if h.mass ≤ 0 then
    BenchmarkVerdict.invalidData
  else if h.metricPassed then
    BenchmarkVerdict.passed
  else
    BenchmarkVerdict.failed

/-- 證明：任何 mass ≤ 0（例如空直方圖）在型別與邏輯上絕不可能得出 passed。 -/
theorem empty_histogram_cannot_pass (h : HistogramSummary) (hm : h.mass ≤ 0) :
    evaluateHistogram h ≠ BenchmarkVerdict.passed := by
  unfold evaluateHistogram
  simp [hm]

end PhysicsOfLight
