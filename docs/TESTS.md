# 測試目錄（Test Catalog）與快捷鍵

## 1. 三層測試
| 層 | 工具 | 命令 | 內容 |
|---|---|---|---|
| 單元 | cargo test | `cd src-rs; cargo test` | 14 項：CDF/真空/上限、RNG 確定、速度夾、parser 拒絕/接受/優先序、exact 反演回合、swap 不變、config round-trip、avg 累積、modulation contrast 判準＋unity_bins、128/256 色散不 panic、QP 均勻密度零力、3D 真空取樣 |
| 後端整合 | in-page selftest | URL 加 `?selftest=1` | 9 項 PASS/FAIL 印畫面＋console：wasm_add、場能量、commits 上限、雙縫 peaks≥3、真空無點、速度夾、parser×2、glue_obstruction_localized |
| 後端物理 | CPU dump | `cargo run --example dump` + `python examples/raw2png.py` | 無 GPU 睇 solver 場（干涉扇形） |
| 全鏈畫面 | playwright | `node scripts/shot.mjs <out> <url> <ms> <scene> <js>` | 真 Chrome+SwiftShader WebGPU 截圖 |
| 理論裁決 | unity matrix | 畫面按鈕或鍵 `u`（1200 步，同步約 40–46 秒） | 5 公式×4 環境矩陣（sc5/sc1/sc3/force7）；每格附 centroid/mass/cv/peaks；`run_unity` JSON |
| 矩陣回歸 | host example | `cargo run --example unity_dbg` | 20 格矩陣一頁列印（P/f） |
| 種子穩健性 | host example | `cargo run --release --example unity_verify -- 1200 6 64` | 6 種子×20 格 pass rate＋centroid/mass 範圍（約 4 分鐘） |
| 解析度回歸 | host example | `cargo run --release --example unity_verify -- 1200 1 96`（或 `128`） | 每格 bins 隨 res 增（24/36/48），20 格矩陣 |
| 紅隊審計 | host example | `cargo run --release --example redteam -- steps|equal|seeds 10` | 步數掃描、guidance/hforce 等價檢查、seeds 0..9 |
| 非瀏覽器・視窗 | minifb | `cargo run --features native --bin pol-native` | CPU raster 768×576 視窗＋splats/hist overlay；鍵 1-4/r/space/esc |
| 非瀏覽器・终端 | Win32 console | `cargo run --features term --bin pol-term` | 120×44 半格真彩；零 crate 依賴 |
| 非瀏覽器・產物 | PNG 序列 | `cargo run --example frames` | 30 幀 192² → frames/；ffmpeg 組 mp4 |

## 2. 快捷鍵（? 開關 help overlay）
| 鍵 | 功能 |
|---|---|
| 1 / 2 / 3 | 場景：shadow / prism / doubleslit |
| p | 粒子＋dominance 尾跡 |
| h | 干涉直方圖 |
| a | 累積打點 |
| d | duel（左 Born 右力律） |
| l | 維度階梯 D=1..4 |
| g | docent 解說 |
| u | 跑統一矩陣（同步 batch ~30s） |
| r | 重抽 commits |
| e | 匯出 signature JSON |
| space | 暫停/繼續 |
| [ ] | obs_width 減/加 |
| ← → | obs 線移動 |
| ? | help overlay |
| 4 | scene: lens (caustics) |
| t | 時間反演（leapfrog exact, 2D 閉箱語義） |
| k | impulse kick |
| c / x / v | 加源 / 刪選中源 / 反轉源符號 |
| Tab | 循環選中源；q / shift+e = 深度 −/+ |
| 拖曳 | 2D: 移力源；3D: 相機軌道（shift=pan, wheel=zoom） |
| URL ?nogpu=1 | 強制 Rust CPU 光柵化 fallback（P3 驗證路） |
| URL ?selftest=1 | in-page 後端自檢 9 項 |

## 3. 手動驗收清單（每里程碑末）
- 三場景切換畫面符 SCENES 描述
- 拖力源：尾跡即時彎
- 權重滑桿全零：尾跡直線
- sweep 來回：Pending↔Committed 可逆
- dims：D=3 格鋭前、D=2 格尾跡
- unity（探索層，非定量驗證）：corpuscular 只在 shadow 綠；wave/born/guidance 三關綠；env 7 現標示為 **Coupling Demo***（只有 hforce 有重力項，非公平否證；E40）
- doubleslit 判準：≥3 峰 + modulation contrast cv≥0.6（微粒 cv≈0.29–0.48；干涉 cv≈0.76–1.02）
- 解析度：64² 6 種子、96²、128² 全部重現 20 格矩陣

## 4. 已知開放項（見 EXPERIMENTS.md）
- E36 的時間平均柱密度估計器已解決 v4 稀疏 trail 噪聲；E37 修復 128/256 色散 crash；E38 紅隊發現已於 E39 全部關閉：
  hforce 經 env7 重力井成為獨立第五公式、直方圖 bins 隨 res 縮放、doubleslit 改用寬 margin 的 cv 判準。
- 256² 只做了色散不 panic 單元測試（E37），完整 20 格矩陣未在 256² 跑（成本 ~8 分鐘/種子）。
- clean fan 美學（相位語義本質有駐波）以 E33 時間平均強度語義呈現。
- S-POL 未實施；S-PROJ/S-GLUE 已以 full-step DFT + band-residual（E19/E21）落地。
- 統一矩陣 in-page 同步 1200 步約 40–46 秒，未做 worker／分幀優化。
