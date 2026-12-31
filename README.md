# Physics of Light (Rust / WASM)

一個以 **Rust + WebAssembly + WebGPU/WebGL2/CPU** 建構的**可重現光物理與導引波互動沙盒**（探索層）與**定量數值驗證平台規格**（Phase 0）。

- **Live 網站**：https://manshingyip.github.io/physics-of-light-rust/
- **物理規格與邊界聲明**：[`docs/PHYSICS_SPEC.md`](docs/PHYSICS_SPEC.md)
- **預先註冊定量基準規格**：[`docs/PREREGISTER.md`](docs/PREREGISTER.md)（Phase 1 執行器尚未實作）
- **實驗與紅隊審計日誌**：[`docs/EXPERIMENTS.md`](docs/EXPERIMENTS.md)（E36–E40）
- **Phase 1–4 參考模板**：[`docs/CODE_TEMPLATES_BUNDLE.md`](docs/CODE_TEMPLATES_BUNDLE.md)（未啟用）

## 這個專案證明了什麼，沒有證明什麼？（誠實定位）

本專案最初源於探索性假說 H：「光是一種力（光力 F_L）」。經多輪數值實驗、紅隊審計與獨立第二意見後，明確劃分為三個層次（詳見 `docs/PHYSICS_SPEC.md`）：

1. **探索層**：WebGPU / WebGL2 / CPU 即時互動視覺化（雙縫、幾何影、稜鏡色散、導引粒子尾跡、重力與電荷外力槽）＋統一矩陣展示，供教學與直覺探索。
2. **驗證層（Phase 0 已定規格，Phase 1 待實作）**：定量檢驗雙縫標度律 `Δy = λL/d`、Snell 定律、公平弱場重力偏折比值 `R = Δθ_GR/Δθ_Newt → 2`、輻射壓 `F_ref/F_abs → 2`、未見盲測與負面控制；只報告數值誤差與收斂階數，不用主觀 PASS/fail 充當證明。
3. **審計層**：公開 E36–E40 紅隊失敗與修復紀錄、預先註冊規格與線上 WASM SHA-256 校驗。

**它沒有做到**：不是「已推翻標準物理或證明大自然存在新光力」的實驗證據。`guidance` 的 `v = J/ρ` 是速度場（m·s⁻¹），不是力（N）；與標準波動理論統計等價。新物理需提出非零 `δF` 並通過 Cassini（`γ−1=(2.1±2.3)×10⁻⁵`）、Fermi GRB（`M1c² > 525 M_Planck c²`）、Bell 實驗約束。

## 統一矩陣現況（互動探索層，非定量驗證）

> 方法論註記（E40）：在無外源（source-free）前三關中，`guidance` 與 `hforce` 物理上等價（僅差 RNG 串流）。第四列 **Coupling Demo (gravity slot)**（原 `env 7 / force`）只有 `hforce` 啟用外加重力槽，屬**架構耦合展示**，不是對 `wave / born / guidance` 的公平否證對決；公平重力偏折見 `docs/PREREGISTER.md` Phase 1 B3。

| 場景 \ 模型 | corpuscular | wave | born | guidance | hforce |
|---|---|---|---|---|---|
| sc5 雙縫干涉 | fail | PASS | PASS | PASS | PASS |
| sc1 幾何影（圓盤） | PASS | PASS | PASS | PASS | PASS |
| sc3 稜鏡折射 | fail | PASS | PASS | PASS | PASS |
| env 7 Coupling Demo | — | — | — | — | DEMO（非公平否證） |

- 判準：doubleslit 為「≥3 峰 + modulation contrast `cv ≥ 0.6`」；shadow 為 `mid < sides`；prism 為 `|centroid−0.5| > 0.02`。全部屬啟發式探索判準。
- 解析度：互動矩陣 64²（6 種子）、96²、128² 可重現同一 20 格結果；256² 只做色散單元測試。

## 紅隊自審與修復時間軸（透明公開）

| 編號 | 發現的問題 | 根因與處理 |
|---|---|---|
| E36 | v4 `guidance@prism` fail／`hforce@prism` pass 不一致 | 稀疏 trail 快照種子噪聲；改時間平均柱密度估計器，6/6 種子穩定 |
| E37 | live prism 色散於 128²/256² panic 凍結 | 色散緩衝區硬編碼 96²；改動態 `w*h` 並補單元測試 |
| E38 | 紅隊：`hforce` 在 source-free 與 `guidance` 等價、舊 `1.5×mean` 峰門檻敏感 | 改 `cv ≥ 0.6`（微粒 0.29–0.48 vs 干涉 0.76–1.02） |
| E39 | 加入 res-scaled bins 與 env 7 重力井，曾稱 hforce 為獨立第五公式 | 數值回歸保留，但該「獨立證據」宣稱於 E40 撤回 |
| E40 | 獨立第二意見指出 env 7 循環論證（只有 hforce 有重力項） | 降級為 **Coupling Demo**；全面轉向預先註冊定量基準（Phase 1 待實作） |

## 測試與重現

```bash
cd src-rs && cargo test --offline                 # 14 unit
# URL?selftest=1                                   # 9 項 in-page 後端自檢
cd src-rs && cargo run --example unity_dbg         # 20 格探索矩陣（4 env × 5 formulas）
cd src-rs && cargo run --release --example unity_verify -- 1200 6 64    # 6 種子穩健性（res=64）
cd src-rs && cargo run --release --example unity_verify -- 1200 1 128   # 解析度回歸
node scripts/shot.mjs out.png <url> <ms> <scene|none> <js|none>          # 全鏈截圖
```
重建 wasm：`cargo build --release --target wasm32-unknown-unknown --lib && wasm-bindgen --target web --out-dir ../pkg --out-name wave_engine target/wasm32-unknown-unknown/release/wave_engine.wasm`（wasm-bindgen 0.2.129）。

## 快捷鍵與畫面語彙

彩色波紋=待定場（色=相位、亮度=機率）｜暗牆/圓盤/楔=場景幾何｜青/橙/品紅尾跡=粒子軌跡（色=主導力）｜白點=已 commit 事件｜右緣青棒=干涉直方圖。
快捷鍵：`?` 開 overlay；`1-4` 場景、`u` 統一矩陣（1200 步，同步約 40–46 秒）、`t` 時間反演、`k` kick、`c/x/v` 源操作、`Tab` 選源。

## 文件地圖

`docs/PHYSICS_SPEC.md` 物理規格｜`docs/PREREGISTER.md` 定量基準鎖定書｜`docs/EXPERIMENTS.md` 實驗與紅隊紀錄｜`docs/TESTS.md` 測試目錄｜`docs/SCENES.md` 場景｜`docs/PROJECT_PLAN.md` 總計劃｜`docs/CODE_TEMPLATES_BUNDLE.md` Phase 1–4 模板｜`docs/archive/README_PATCH_AND_DATA.md` 定位補丁與實測 CSV 說明。

## 架構一句話

L1 Rust/WASM（狀態+隨機性唯一持有者）→ L3 TS bridge（零拷貝 view）→ L2 WGSL/GLSL（無狀態投影）；
渲染三層：WebGPU 增強 → WebGL2 universal → Rust CPU raster 保險絲（任何環境禁止黑屏）。
