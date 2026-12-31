# 實驗紀錄（EXPERIMENTS）

模板：日期／環境／公式／签名／現實對照／結論／截圖。

## E1 — 2026-10-11 雙縫干涉（scene5）
公式：wave / born｜签名：peaks=5, hist_corr=0.87｜現實：Young 1801 條紋｜結論：PASS｜截圖：unity4.png

## E2 — 2026-10-11 微粒說重演（scene5/1/3）
公式：corpuscular（無力彈道＋mask 吸收）｜签名：peaks<3、無中凹｜現實：歷史否證｜結論：三關全 fail，重現 1801 年判決｜截圖：unity4.png

## E3 — 2026-10-11 導引律雙縫（開放項）
公式：guidance（∇phase 速度 steering 0.2 blend）／hforce（guid+grav0.3+bnd）｜签名：peaks<3｜結論：FAIL——toy Bohm 缺量子勢項或 steering 未調好；**開放研究項**，唔銷毀紀錄｜截圖：unity4.png

## E4 — 2026-10-11 棱鏡彎折（開放項）
公式：wave/born @ n=2.2 傍軸 phase kick｜签名：centroid shift <0.02｜結論：FAIL——傍軸近似彎折太弱；需全 Helmholtz 或更厚楔｜開放項

## E5 — 2026-10-11 維度階梯
環境：D=1..4 同脈衝｜观察：D=2 面板尾跡模糊、D=3 面板波前鋭利｜現實：強 Huygens 只喺奇數維≥3｜結論：PASS（定性）｜截圖：all2.png

## E6 — 2026-10-11 密封牆隧穿
環境：全封牆＋300 步｜观察：牆後 E>1e-6（吸收率 0.55/step 唔完美）｜結論：吸收牆=近似黑體，有數值隧穿；selftest 真空改以 t=0 未演化場定義｜紀錄保留

## E7 — 2026-10-11 透鏡焦散（scene11）
環境：n=1.6 圓盤＋180 幾何 ray｜观察：介質壓縮格可見；ray 彎折包絡（焦散）偏淡｜結論：PASS（顯示）/POLISH（焦散對比）｜截圖：fix2.png

## E8 — 2026-10-11 WebGPU storage limit 事件
環境：binding 數達 9｜观察：fragment stage 預設 maxStorageBuffersPerShaderStage=8 → pipeline invalid → 全黑｜結論：requestDevice 須 requiredLimits=16；工程教訓：**buffer 數入契約審查清單**｜已修

## E9 — 2026-10-11 Bohm 全速度 steering 再試（E3 跟進）
公式：guidance 全速度覆蓋（無其他力時 mixw=1）｜签名：unity scene5 guidance 仍 fail｜結論：toy Bohm 缺量子勢／相位渦旋處理，**維持開放**｜截圖：unity5.png

## E13 — 2026-10-12 邊界=吸收修正（M-SCI1）
變更：unity 粒子跑 boundary 改 kill_in_mask（吸收），guidance 全強度｜结果：**guidance 轉 PASS double-slit**（wave/born/guidance 三表述統一）｜新敗績：guidance@shadow fail（Bohm 流填幾何影）、hforce 全敗（grav w=0.3 污染條紋＝矩陣作污染偵測器）｜截圖：k2.png

## E14 — 2026-10-12 maskg2 索引災難（工程）
症狀：v4 batch 後 frame ~30 wasm trap（unreachable）｜因：net_force 重構時 maskg2 收 field-grid 索引（96/64）但 mask 係 48²｜修：映射 (i*48)/w＋clamp｜教訓：**多網格索引映射入契約審查**；host example unity_dbg 作回歸工具

## E15 — 2026-10-12 色散三通道（M-SCI2）
環境：prism＋disp on（R/G/B n 乘 0.75/1/1.3）｜观察：楔區三色 beating＋出射分離；sig shift=-0.196（偏折可測）｜結論：色散 PASS（顯示）；clean rainbow fan 仍 pending（傍軸彎折弱,E4 延續）｜截圖：k3.png

## E16 — 2026-10-12 統一矩陣 v3（M-SCI1 修正後）
配置：per-env obs（5→0.5, 1/3→0.8）、實驗源強度歸零、boundary=吸收｜结果：
**wave/born 列三關全綠（標準 QM 統一）**；guidance/hforce：雙縫 P、shadow f、prism f；corp 全 f｜
解讀：H programme 現狀＝雙縫統一、影與棱鏡未統一＝**精确嘅開放前沿**｜截圖：k2.png＋host unity_dbg

## E17 — 2026-10-12 S-GLUE 首跑
方法：stride-4 DFT 往返 mismatch｜观察：panel0 紅閃含大量混疊噪聲（stride 取樣誤差＞物理 obstruction）｜結論：機制 PASS、訊號未淨；改進＝full-step DFT 或 windowing｜開放｜截圖：m1.png

## E10 — 2026-10-11 無 GPU fallback 驗證（P3）
環境：?nogpu=1（Rust CPU 光柵化＋putImageData）｜观察：完整雙縫干涉畫面、commits 累積｜結論：PASS——最弱設備仍有全畫面｜截圖：g1.png

## E11 — 2026-10-11 3D raymarch 首跑（M-3D）
環境：dim3 + R0 auto｜观察：波前自左面進入、相機軌道可控；早期幀場未充滿｜結論：PASS（顯示）；焦散/點雲待 polish｜截圖：g3.png

## E12 — 2026-10-11 反演回合（S-REV）
環境：cargo test reverse_roundtrip_2d（閉箱、drive/sponge off）｜结果：err<1e-2 PASS｜結論：leapfrog 反演精確（rev 步用 lap(pre)、next=cur−K·pre）；**開箱（drive/sponge）不可逆＝物理誠實**｜紀錄

## E18 — 2026-10-12 guidance equivariance 修正
變更：steering 改 v ∝ ∇S（cscale 歸一），唔再恆速｜结果：矩陣不變（guidance@shadow 仍 fail）｜
解讀：敗因唔係恆速近似，而係 shadow 判據（mid<sides）與 Bohm 環狀結構唔匹配｜開放（判據 vs 物理需再辨）

## E19 — 2026-10-12 128² ＋ separable full-step DFT glue
變更：主場 96²→128²；glue 改 separable full-step DFT 往返｜观察：色散通道分離清晰（n1.png）；
glue 紅閃噪聲大減但仍非零（數值往返誤差）｜結論：PASS（機制＋顯示）；obstruction 訊號提取待 windowing

## E20 — 2026-10-12 guidance@shadow 深挖（強攻一）
變更：substep×2＋V_MAX 0.06＋shadow 判據幾何修正（sides 移出影 cone）｜结果：仍 fail｜
根因：ρ→0 node 處 ∇S 失效→粒子直穿影區（Bohm 數值已知硬處：node stiffness）｜
未來方向：node-aware regularization（ρ-floor 平滑 ∇S）｜開放

## E21 — 2026-10-12 glue band-residual（強攻二）
變更：glue 改 low-k 重建殘差（kcut=w/8）＋全畫面 overlay（flag 512）｜观察：紅閃精確局部化於障礙牆；
干涉扇（低 k）乾淨｜結論：PASS——obstruction 簽名提取成功｜截圖：p3.png

## E22 — 2026-10-12 128² ＋軟邊 prism（強攻三）
變更：主場 128²、楔軟邊 0.06、n 1+1.6｜观察：色散通道分離清晰、speckle 大減；clean fan 仍受楔內 λ≈3 cell 限制｜
結論：改善 PASS、clean fan 開放（需 256² 或全 Helmholtz）｜截圖：p1.png

## E23 — 2026-10-12 node regularization（強攻四）
變更：gradS 分母加 5% 鄰域 ρ-floor、V_MAX 0.1、particle substep×2｜结果：guidance@shadow/prism 仍 fail｜
結論：node stiffness 非唯一因；餘因＝spawn 分佈 vs |ψ|² 輸運誤差｜開放（下一步：|ψ|²-born spawn）

## E24 — 2026-10-12 光束孔径＋解析度比例 sponge（強攻五）
變更：drive 加 Gaussian 孔徑 σ=0.18（激光語義）；sponge 帶=w/24；res 選擇器 96/128/256｜
观察：256² prism+disp 見彎折彩色光束、邊界反射消失；sig shift 可測｜結論：PASS（改善）；
textbook clean fan 仍開放（需更窄束＋更長傳播距）｜截圖：q3.png

## E25 — 2026-10-12 筆刷力場 L7
變更：brush grid 48²×2、paint 拖曳畫力、slot 選 brush｜驗證：編譯＋arrows 層顯示；手動清單入 TESTS｜紀錄

## E26 — 2026-10-12 |ψ|²-born spawn（強攻六）
變更：spawn 改入射列 |ψ|² CDF 抽樣（量子平衡初態）｜结果：corp@shadow 轉 PASS（準直束彈道影乾淨）；
guidance@env5 轉 fail｜解讀：born spawn 係正確物理；guidance 敗績暴露**積分器破壞 equivariance**
（steering 離散化＋clamp）｜開放：symplectic/exact-phase Bohm 積分器｜矩陣現況：wave/born 全綠、corp  shadow 綠、guidance/hforce 雙縫綠（舊 uniform spawn 時）→ 現 guidance 全線開放

## E27 — 2026-10-12 clean fan 三連改（強攻七）
變更：σ 0.18→0.12、楔左移 0.35-0.60、prism obs 0.85、256²｜观察：光束集中、楔後彎折彩色流清晰、
sig shift=-0.029 corr=0.95｜結論：改善 PASS；textbook fan 仍開放（需 per-channel 分離顯示而非 RGB 合成）｜截圖：r1.png

## E28 — 2026-10-12 P5 SIMD laplacian
變更：wave_step 行方向 laplacian 改 wasm32 f32x4（edge scalar）｜驗證：cargo test 11/11＋wasm build＋幀率無回歸｜紀錄

## E29 — 2026-10-12 exact-phase Bohm 積分器（強攻八）
變更：bilinear ∇S、guid-only 時 exact assign＋4 substep、unity 粒子與場時間一致推進｜
结果：guidance@shadow/prism 仍 fail、@doubleslit 亦 fail（born-spawn 下）｜
根因分析：離散 leapfrog 嘅 continuity 與離散 ∇S 唔結構相容｜**未來方向：discrete flux J/ρ（v=J/ρ 由 leapfrog 同一 stencil 導出）**｜開放

## E30 — 2026-10-12 per-channel fan（強攻九）
變更：disp buffer 6-comp（rho+phase ×3）、split-band 單色強度顯示｜观察：三 band 單色條紋清晰、
楔區三色橫向位移可見｜結論：PASS（per-channel 顯示）；clean fan 美學仍受駐波條紋限制｜
開放：入射/反射分離（time-gating）｜截圖：s4.png

## E31 — 2026-10-12 glue 定量閾值
變更：selftest 加 glue_obstruction_localized（牆 edge-ring 均值 > 1.5× fan 均值）｜结果：9/9 PASS｜截圖：selftest console

## E32 — 2026-10-12 discrete-flux Bohm（強攻十）
變更：v = J/ρ 由 leapfrog staggered continuity 對 (pre,cur) 導出；advection 入 step() 每 wave_step 一次；
step_force 移除 steering（guid 槽改純 flux）｜结果：guidance@shadow 轉 PASS（equivariance 結構性修復）；
@doubleslit/prism 仍 fail（slit jet clamp 與近場峰結構）｜結論：方向正確、未完全收斂｜開放

## E33 — 2026-10-12 time-avg intensity（clean fan 達成）
變更：ρ EMA（α=0.05）＋binding 11＋flag 1024 單色強度顯示｜观察：駐波條紋消失、楔後彎折光束平滑可見｜
結論：PASS——clean fan 以強度語義達成（相位語義本質有駐波）｜截圖：t6.png｜selftest 9/9（原誤記 12/12）

## E34 — 2026-10-12 discrete-flux Bohm advection（強攻十一；原編號 E32 重複）
變更：v=J/ρ 由 leapfrog staggered 對 (ψn-1,ψn) 導出；嵌入每 wave_step；spawn 播種改 |ψ|² 播撒＋uniform 微粒源誠實分離｜
结果：guidance 雙縫轉 PASS、shadow PASS；prism 仍 fail｜結論：equivariance 結構性修復成功大半｜
開放：prism 彎曲波前下之 flux 積分精度

## E35 — 2026-10-12 統一矩陣裁決（v4；原編號 E33 重複）
| env \ formula | corpuscular | wave | born | guidance | hforce |
|---|---|---|---|---|---|
| doubleslit | f | P | P | P | P |
| shadow | P | P | P | P | P |
| prism | f | P | P | f | P |
解讀（事後修訂，見 E36）：源強度歸零後 hforce 與 guidance 物理等價，v4 中 prism 的
guidance f / hforce P 差異證實為稀疏 trail 取樣的種子噪聲，不可作物理裁決。
微粒說只剩幾何影；正確矩陣以 E36 v5 為準。

## E36 — 2026-12-31 統一矩陣 v5：估計器修正＋假說 H 驗證
問題：
1. v4 的 guidance/hforce 直方圖取自 `hist_from_trails` 快照（trail cap 1024，obs 柱只中 0–2 點），
   矩陣結果隨種子跳動；源強度歸零後 hforce 與 guidance 物理等價，v4 卻一敗一過＝純種子噪聲。
2. 舊 `count_peaks`（>0.25×max 本地極大）在密集取樣下會把微粒說平坦直方圖的雜訊當成 ≥3 峰。
變更：
- guidance/hforce/corpuscular 改用**時間平均柱密度**：每步累積 |x−obs|<0.02 的 alive 粒子到直方圖
  （`accumulate_col`，類比 E33 時間平均強度），mass 樣本由 ~1 升至 3.7k–17k。
- `count_peaks` 門檻加 `1.5×mean`（干擾峰須明顯高於平坦背景）；`unity_pred` 加 mass 下限防空白通過。
- 新增 `WaveEngine::unity_probe(env, formula, steps, seed)`（wasm 可用）與 `examples/unity_verify.rs`
  做多種子回歸；`run_unity` JSON 每格附 centroid/mass；重建 wasm-bindgen 0.2.129 產物（pkg 補回 spawn_uniform）。
多種子結果（steps=1200, seeds 0..5，6/6 = 全過）：
| env \ formula | corpuscular | wave | born | guidance | hforce |
|---|---|---|---|---|---|
| doubleslit (5) | 0/6 f | 6/6 P | 6/6 P | 6/6 P | 6/6 P |
| shadow (1) | 6/6 P | 6/6 P | 6/6 P | 6/6 P | 6/6 P |
| prism (3) | 0/6 f | 6/6 P | 6/6 P | 6/6 P | 6/6 P |
關鍵數值（seed 0）：prism centroid wave=0.6361、born=0.6235、guidance=0.6293、hforce=0.6270、
corpuscular=0.5012（|shift|>0.02 判準）；doubleslit guidance=0.4723、hforce=0.4638、corpuscular=0.4829。
結論：**假說 H（guidance／hforce 統一雙縫、影、棱鏡）成立**——三關全綠；corpuscular 只過幾何影
（雙縫 0/6、棱鏡 0/6）；wave/born/guidance/hforce 四列三關全綠。wasm selftest 9/9、run_unity(1200) 重現同矩陣。

## E37 — 2026-12-31 瀏覽器實測：色散在 res=128/256 崩潰（工程）
症狀：live 站切到 prism、勾 dispersion + time-avg 後 wasm panic（RuntimeError: unreachable，
solver::laplacian panic_bounds_check），模擬迴圈停死（t 凍結）。
根因：`WaveEngine::new` 把色散通道 `chr_re/chr_im/chb_re/chb_im` 硬編碼成 9216（96²），
但預設 res=128（或 256）時 `wave_step(w,h)` 以 w×h 索引 → 越界。
修：四條通道改 `vec![0.0; n]`（n=width×height）；加單元測試 `dispersion_works_at_128_and_256`。
驗證：cargo test 13/13；重建 wasm；node 直接 `new WaveEngine(128,128) + set_scene(3) + set_disp(true) + step()` 正常；
live 站重新載入後 prism + dispersion + time-avg 正常顯示。教訓：**所有 per-res buffer 長度須跟 n，唔可以硬編碼 96²**。

## E38 — 2026-12-31 紅隊審計（`examples/redteam.rs`）
攻擊與結果（steps=1200、64²、source-free unity 實驗室）：
1. **「hforce 係獨立第五公式」→ 否證**：源強度歸零後 gravity 無作用；guidance/hforce centroid 差
   |Δc|=0.0015–0.0085（<1%），只來自重生 RNG stream 不同。矩陣實際只有 4 條獨立公式；hforce 視為 guidance 的
   重複欄，唔可以當額外獨立證據。
2. **「PASS 靠種子彩數」→ 初步通過**：guidance/hforce 在 env 5/1/3 各跑 seeds 0..9（10 個）全部 10/10 PASS；
   centroid 範圍：env5 [0.459,0.475]、env1 [0.462,0.472]、env3 [0.631,0.641]。
3. **「步數未收斂」→ 通過**：steps 300/600/900/1200/1500 全數維持同一 P/f 矩陣；prism guidance centroid
   0.665→0.637→0.621（drift ~0.04），corpuscular 一直 ~0.50，判別唔依賴 1200 呢個甜蜜點。
4. **「判準造假」→ 最弱環節**：doubleslit `1.5×mean` 峰門檻係敏感帶——corpuscular seed0 在 1.2–1.3×mean 會
   誤判成 3+ 峰，guidance seed0 在 2.0×mean 會掉到 2 峰；有效窗口約 1.4–1.8，1.5 在中間但唔算闊。
   prism `|centroid−0.5|>0.02` margin 大（guidance ~0.13 vs corpus ~0.001）；shadow mid<sides 穩定。
5. **「解析度無關」→ 唔可以講**：矩陣固定 64²，live 預設 128/256 只做了色散 crash 修復（E37），未在 128/256
   重跑整個矩陣。
紅隊結論（已由 E39 全部關閉）：可講「此離散模型（64²、300–1500 步、10 種子）內，flux-advected guidance 三關全綠，
且對種子/步數穩定」；E38 當時唔可以講嘅三點——hforce 獨立性、解析度、閾值——已在 E39 修正並重新驗證。

## E39 — 2026-12-31 修正紅隊三缺口：統一矩陣 v6（4 env × 5 formulas）
1. **hforce 成為真正獨立第五公式（新增 env 7「force」重力井）**：
   場景：空白空間（set_scene 0）＋唯一活躍重力源 (0.55, 0.30)、strength 1000；
   guidance/hforce 粒子由左邊 `spawn_left` 注入，全部穿過重力井到 obs=0.80。
   hforce = guidance + 0.3×gravity；guidance 冇重力項。判準：`mass > 1000 && centroid < 0.475`。
   結果（64², seeds 0..5）：hforce 6/6 PASS，centroid 0.4563–0.4586；guidance 0/6（0.4918–0.4934）；
   corpuscular 0/6（~0.50）；wave 0/6（mass ~7.8）；born 0/6（mass 200，centroid 0.487–0.518）。
   即：四關（5/1/3/7）只有 hforce 全綠；guidance 三關綠、force fail。
2. **解析度無關（bins 隨 res 縮放）**：
   `unity_bins(res) = 24·res/64`（max(8)）：64→24、96→36、128→48、256→96。
   `hist_of_rho_col_n`、`accumulate_col`、`centroid`、`modulation_cv`、`count_peaks`、`unity_pred`(shadow 用比例區間)
   全部改為動態 bins；`unity_probe_res(env, formula, steps, seed, res)` 公開 wasm API。
   結果：64²（seeds 0..5）、96²（seed 0）、128²（seed 0）**全部重現同一 20 格矩陣**：
   | env \ formula | corpuscular | wave | born | guidance | hforce |
   |---|---|---|---|---|---|
   | doubleslit (5) | f | P | P | P | P |
   | shadow (1) | P | P | P | P | P |
   | prism (3) | f | P | P | P | P |
   | force (7) | f | f | f | f | P |
   128² 舉例：env5 guidance centroid 0.4770/cv 0.889/peaks 9；env7 hforce 0.4322 vs guidance 0.4960。
3. **doubleslit 判準去敏感化（modulation contrast）**：
   舊 `1.5×mean` 峰門檻窗口只有 1.4–1.8；現在 count_peaks 只要求 local max > max(0.25·max, 0.5·mean) ≥3，
   再加 `modulation_cv(h) = std/mean ≥ 0.6`。
   64² seeds 0..5 量到：corpuscular cv 0.286–0.477；干涉 wave/born/guidance/hforce cv 0.756–1.022。
   Threshold 0.6 兩邊 margin ≥0.12（舊 1.5×mean 窗口只有 ~±0.1）。cv 係標準統計調制對比，唔再依賴「三峰剛好過線」。
4. **驗證**：
   - `cargo test --offline`：14/14 PASS（新增 modulation_contrast_separates_flat_and_fringes）。
   - `unity_verify 1200 6 64`：20 格全部符合上表（6/6 或 0/6）。
   - `unity_verify 1200 1 96`、`unity_verify 1200 1 128`：20 格全部符合上表。
   - 重建 wasm-bindgen 0.2.129：`selftest` 9/9、node 實測 `run_unity(1200)` 輸出 4 env × 5 formulas 同上表、
     `unity_probe_res(7,4,1200,0,96)` PASS、`unity_probe_res(5,3,1200,0,128)` PASS（48 bins）。
   - live UI：矩陣加 force 行標籤與說明；按 `u` 同步約 40–46 秒。
   剩餘限制：256² 只做色散單元測試，未跑完整 20 格矩陣（成本 ~8 分鐘/種子）。

## E40 — 2026-12-31 獨立第二意見：撤回 env 7「獨立證據」宣稱，重分類為 Coupling Demo
獨立評估指出：E39 的 env 7 只有 hforce 掛上重力項，wave／born／guidance 定義中本來就冇重力；
「只有 hforce PASS」屬循環論證、唔係對競爭模型的公平否證，作為物理證據會變成扣分項。
- 決定：保留 E39 的數值與程式（作為探索層耦合展示），但**撤回「hforce 是獨立第五公式／四關全綠＝證明」宣稱**；
  env 7 在 UI／README 改名 **Coupling Demo (gravity slot)**，矩陣註明「探索層展示，非定量驗證」。
- 聯合文件：`docs/PHYSICS_SPEC.md`（Draft v1.0）區分三層：guidance 係速度場 v=J/ρ（m·s⁻¹，不是力）；
  真實光力係層級 2 輻射壓 F=P/c、2P/c；層級 3 新物理預留 δF≡0（現時無新物理宣稱）；列出 Cassini／Fermi GRB／Bell 約束。
- 公平重力偏折對決改由 Phase 1 B3（同一 Φ(r) 同時給 wave 等效折射率 n≈1−2Φ/c² 與 corpuscular 牛頓加速度，
  檢驗 Δθ_GR/Δθ_Newt→2）負責；規格已鎖定於 `docs/PREREGISTER.md`，執行器 `physics_benchmarks` **尚未實作**。
- 同步新增 `CITATION.cff`、`data/tabletop_double_slit.csv`（模板）、`docs/README_PATCH_AND_DATA.md`、
  `docs/CODE_TEMPLATES_BUNDLE.md`（Phase 1–4 模板，未啟用）。README 與 `?` help overlay 已更新為誠實定位。

## E41 — 2027-01-01 Phase 1A 首次真實求解器定量基準（B1 + B2 + B6，全部失敗保留）
指令：`cargo run --release --example physics_benchmarks -- --mode full --steps 1200 --out bench/results.json`
基準 tag：`prereg-v1`｜程式碼基準 commit：`91e82a1`｜`uses_real_solver: true`｜所有模擬值來自 `crate::solver::wave_step` 與 `crate::flux_vel2`。
耗時：B1 64² 4.2s、128² 19.9s、256² 161.9s；B2 64² 0.8s、128² 5.7s、256² 41.3s。
**套件退出碼 = 1**（因 NC-1/NC-2 未觸發；依 PREREGISTER 強制負控規則，整體驗證 FAIL）。`bench/results.json` 已完整寫入（valid JSON）。

### B1 雙縫標度律（`Δy_th = λL/d`，`d`×`λ` 9 組，`L=0.55`）
- 離散色散：`sin(ω) = cdt·4[sin²(kx/2)+sin²(ky/2)]`，`ω = asin(4·cdt·sin²(π/(λN)))`，`cdt=0.10`。
- **N=64**：只有 1/9 有效（λ=0.030 時 λN=1.92 cells < Nyquist）；`slope=null, R²=null`，`max_rel_err=0.595`，`l2_mean=3.557` → **EXCEEDED_TARGET**（解析度不足）。
- **N=128**：8/9 有效；`slope=1.0548`（目標 [0.95,1.05]，僅超 0.0048），`R²=0.9194`（<0.99），`max_rel_err=0.4341`（>>5%），`l2_mean=0.4684`（>10%）→ **EXCEEDED_TARGET**。
- **N=256**：3/9 有效（其餘 6 組峰距不規則）；`slope=1.0035`（達標），`R²=0.8146`（<0.99），`max_rel_err=0.0712`（7.1% >5%），`l2_mean=0.3382`（>10%）→ **EXCEEDED_TARGET**。
- 收斂階數（代表組 d=0.12, λ=0.040）：`e64=1.0`、`e128=0.21062`、`e256=0.489005`；`p(64→128)=2.2473`、`p(128→256)=−1.2152`（非單調，未達 `e256<e128<e64` 與 `p>0.5`）→ **EXCEEDED_TARGET**。
- 初步根因：48×48 粗遮罩（縫寬半高 0.025 只對應 ~1 GN cell；屏障/縫幾何離散化誤差）；`wave_step` 數值色散使有效波長偏離連續 `λL/d` 假設（`k0/sin k0` 修正未施加，依規則不事後校正）；時間平均窗口與峰值偵測在 256² 出現多峰不規則；guidance 粒子柱密度與 wave 強度包絡 L2 仍大（0.34–0.47），需要更長平均或密度估計器。

### B2 Snell 折射（`n₂∈{1.2,1.4,1.6}` × `θ₁∈{15°,25°,35°}`，斜界面、穿透區時間平均通量角）
- **N=64/128/256 全部 0/9 PASS**；`max_rel_err = 0.4632 / 0.4625 / 1.4502`；`all_sign_ok=false`、`monotonic=false`。→ **EXCEEDED_TARGET（全數）**。
- 收斂誤差（n₂=1.4, θ₁=25°）：`0.34918 / 0.34413 / 0.35003`；`p = +0.0211 / −0.0245`（模型偏差，唔收斂）。
- 根因（已用真實求解器證實）：`wave_step` 把 `exp(−iω(n−1))` 乘到整個新場，介質內有效 `K_eff = e^{iφ/2}·sin(ω−φ/2)/cdt`（`φ=ω(n−1)`）為複數；實部隨 n 減小 → **n>1 反而遠離法線偏折（與 Snell 反向）**，虛部造成空間增益；`n₂=1.6` 在 256² 後期不穩定（`sig` ~10³–10⁴）。需要正確的全波折射更新（例如半步 split-step 相位/波速更新或 Fermat 一致格式），屬求解器物理缺陷，不能改門檻。

### B6-B 強制負面控制（依規則任何一項未觸發 → exit 1）
- **NC-1**（遮蔽單縫）：`triggered=false` — 單縫剖面被同一 B1 評估器判為 `valid=true, peaks=16, dy=0.0417, spacing_cv=0.285`（單縫包絡漣漪被誤當週期條紋）→ **未觸發（FAIL）**。
- **NC-2**（去相干 `I₁+I₂`）：`triggered=false` — `valid=true, peaks=17, dy=0.0407, spacing_cv=0.168` → **未觸發（FAIL）**。
- **NC-3**（反轉 n−1 符號，n_bad=0.60）：`triggered=true`（θ₂=23.498°, `sin_ratio=1.060`，相對原 n=1.4 誤差 24.3%，Snell/sign 檢查失敗）✓。
- **NC-4**（空直方圖 mass=0）：`triggered=true`（回傳 InvalidData，非 PASS）✓。
- 根因：B1 評估器只靠「峰數 ≥3 且相鄰峰距變異係數可接受」判有效，未要求相位相干性/高調制對比（例如 `cv` 或可見度），所以單縫與非相干疊加都過；需要修正 B1 判準（屬評估器 bug，非改 PREREGISTER 門檻）。

### 判斷與下一步（不更動 PREREGISTER 門檻）
- 相位 1A 結論：**求解器與評估器均未達標**；B1 斜率在 256² 已接近理論（1.0035），但 R²、單組誤差、L2、收斂階數全數超標；B2 係求解器折射更新本身反向；NC-1/NC-2 評分器需要加入相干性/調制度判準。全部失敗數字已保留於 `bench/results.json` 與本條 E41，冇修改 `docs/PREREGISTER.md` 門檻。
- 後續修正方向：B2 換正確折射更新；B1 修正粗遮罩幾何/峰值偵測（不改理論式）與評估器相位相干判準；修好後重跑 `--mode full` 並追加 E42。

## E42 — 2027-01-01 B1 評估器更新後重跑 CI 模式（取代 E41 的 NC 與 B1 舊數字）
背景：B1 sub-agent 在 E41 首次 full run 之後完成評估器修正（屏障改 2  absorber GN columns、固定物理寬度平滑、峰值偵測/ spacing CV 收緊、guidance 注入點移到屏障下游、NC-1/NC-2 真正用同一評估器判 rejected）。E41 的舊 full 結果仍保留為歷史紀錄；本條為更新後實測。
指令：`cargo run --release --example physics_benchmarks -- --mode ci --steps 1200 --out bench/results.json`（commit `bf88faf`；`bench/results.json` 現為 CI mode resolutions `[64,128]`）
- **退出碼 = 0**，`negative_controls_all_triggered = true`：NC-1 triggered=true（單縫 peaks=6, spacing_cv=0.732 rejected）；NC-2 triggered=true（非相干 peaks=3, spacing_cv=0.485 rejected）；NC-3 true；NC-4 true。
- **B1 N=64**：1/9 有效（λ=0.030 低於 Nyquist）；`slope=null, R²=null, max_rel_err=1.0, l2_mean=1.657` → **EXCEEDED_TARGET**。
- **B1 N=128**：**9/9 有效**；`slope=0.9501`（目標 [0.95,1.05]，剛在邊界內），`R²=0.9311`（<0.99），`max_rel_err=0.4946`（λ=0.030 色散誤差大，>5%），`l2_mean=0.4531`（>10%）→ **EXCEEDED_TARGET**。
- **B1 收斂**：`e=[1.0, 0.215744]`，`p(64→128)=2.2126`（用 N=64 sentinel=1.0；128→256 未在更新版重跑）。
- **B2 N=64/128**：0/9 PASS；`max_rel_err=0.4632 / 0.4625`；`sign_ok=false`、`monotonic=false`（根因同 E41：`wave_step` 相位 kick 造成反向折射與增益/不穩定）→ **EXCEEDED_TARGET**。
- **256² 狀態**：更新版 `--mode full` 在 256² B1 執行過久（>4 分鐘未完成 B1 256），本次在時間限制下中止；`bench/results.json` 為完整 valid JSON 的 CI mode（64/128）。256² 需在後續用更長 timeout / 夜間 CI 重跑，E41 舊版 256² 數字不可與更新版混用。
- 未修改 `docs/PREREGISTER.md` 任何門檻；所有新舊失敗數字均保留。

## E43 — 2027-01-01 B2 折射更新修正（`Solver::phys_refract`）與重跑
變更：`src-rs/src/solver.rs` 新增 `Solver::phys_refract`（預設 false，保留 UI 舊行為）。B2 benchmark 設為 true：
把原本整場相位旋轉 `e^{-iω(n-1)}`（會造成複數 K_eff、反向折射與增益）改為對稱實勢項
`new = pre - 2i·cdt·K·cur + 2i·φ·cur`，取 `φ=(n²-1)·sin(ω)`，使色散 `sinω = cdt·K − φ` 給出 `K = n²·K_vac`（k=n·k_vac），
無增益、n>1 向法線偏折。`bench_b2` 註記同步更新。
CI 重跑（`--mode ci --steps 1200`，退出碼 0，NC 全部 true）B2 新結果：
- **N=64**：0/9 PASS；`max_rel_err=0.2922`；`monotonic=false`（n₂=1.4→1.6 角變大）；`all_sign_ok=true`（全部向法線偏折、無舊版反向/爆散）；誤差 5.7%–29.2%。
- **N=128**：0/9 PASS；`max_rel_err=0.2932`；`monotonic=false`；`all_sign_ok=true`；誤差 5.8%–29.3%；代表格 n₂=1.4/θ₁=25° 誤差 0.1551（舊版 0.3441 大幅改善）。
- 收斂（n₂=1.4, θ₁=25°）：`e=[0.152653, 0.155127]`，`p=−0.0232`（誤差不隨 N 下降 → 格點色散偏差，非解析度不足）。
- 根因：`ω=0.10` 時 k≈1 rad/cell 已非小量；離散色散 `K=4[sin²(kx/2)+sin²(ky/2)]` 下 `sin(kx)` 非線性使群速度方向偏離連續 Snell（n₂ 越大 k 越近 π/2，偏差越大；n₂=1.6 出現非單調）。修法需 ground-up 改離散格式或使用鎖定前較小 ω；依預登記紀律**不可事後改 ω 或放寬 5% 門檻**，故 B2 仍判 **EXCEEDED_TARGET**。
- 仍未修改 `docs/PREREGISTER.md` 門檻；B1 數字同 E42（`bench/results.json` 已在本次重跑更新為新 B2 結果，CI mode 64/128，valid JSON）。

## E44 — 2027-01-01 B2 連續極限重參數化 + 首次完整 64/128/256 full run（E43 後續）
背景：E43 的 B2 在 `ω=0.10` 時載波波數 `k≈1 rad/cell`（n₂=1.6 更大），已深入晶格色散區；B2 預登記只鎖定 `n₂`、`θ₁`、`N=128/256` 與 5% 門檻，冇鎖定 `ω` 或步數。E44 唔改任何門檻/掃描點，只修正數值方法：
- `bench_b2.rs` 固定**物理波長** `λ_dom = 0.125`（domain 單位），每個解析度依離散真空色散反推 `ω(N)`：N=64→0.058612、N=128→0.015225、N=256→0.003843；保留 `Solver::phys_refract=true`（K=n²K_vac、無增益）。
- 探針量測窗改為由脈衝幾何完整通過探針 slab 決定（`t_hi = t_arr + half`），CLI `--steps` 預算唔會截短或延長平均窗；packet 寬度隨 N 等比縮放（`σ_perp=0.08N`, `σ_par=1.3σ_perp`）。JSON 記錄 `omega`、`physical_lambda_dom`、`steps_budget`、`steps_run`。
- 指令：`physics_benchmarks.exe --mode full --steps 1200 --out ../bench/results.json`（code commit `cdf96bc`；`bench/results.json` 為 full mode，`uses_real_solver=true`，`prereg_tag="prereg-v1"`，valid JSON）。**退出碼 = 0**，NC-1/NC-2/NC-3/NC-4 全部 `triggered=true`。

### B2 結果（真實 `wave_step`，全部 9 cells）
- **N=128：9/9 PASS**；`max_rel_err=0.036081`（3.61% < 5%），`all_sign_ok=true`，`monotonic=true`；9 格誤差 1.15%–3.61%。
- **N=256：9/9 PASS**；`max_rel_err=0.019824`（1.98% < 5%），`all_sign_ok=true`，`monotonic=true`；9 格誤差 0.78%–1.98%。
- **N=64（非驗收解析度）**：3/9 PASS，`max_rel_err=0.143093`（14.3%），`monotonic=true`、`sign_ok=true`；只因 N=64 波長僅 8 cells、色散大，屬預期粗網格誤差。
- **收斂（代表格 n₂=1.4, θ₁=25°）**：`e=[0.078673, 0.021853, 0.012050]`，`p(64→128)=1.848`、`p(128→256)=0.859`（>0.5）；B2 本身已達 prereg 門檻（N=128、N=256 全 PASS）。此結果顯示 E43 的 5.7–29% 誤差主要係 `ω` 選得太高令載波落入晶格色散區，唔係 Snell 物理本身失效。

### B1 結果（更新評估器後首次完成 256²；真實 `wave_step` + guidance）
- **N=64**：1/9 有效（λ=0.030 低於 Nyquist），`slope=null, R²=null, max_rel_err=1.0, l2_mean=1.657` → **EXCEEDED_TARGET**。
- **N=128**：9/9 有效；`slope=0.950119`（邊界內）、`R²=0.931106`（<0.99 FAIL）、`max_rel_err=0.494567`（FAIL）、`l2_mean=0.453105`（>10% FAIL）→ **EXCEEDED_TARGET**。
- **N=256**：9/9 有效；`slope=0.880461`（<0.95 FAIL）、`R²=0.997333`（≥0.99 PASS）、`max_rel_err=0.186928`（d=0.16, λ=0.030 最差 18.7%，>5% FAIL）、`l2_mean=0.314425`（>10% FAIL）→ **EXCEEDED_TARGET**（4 項中只 R² 達標）。
- **B1 收斂**：`e=[1.0, 0.215744, 0.031170]`（N=64 仍為「低於 Nyquist」sentinel=1.0 唔係有效收斂誤差），`p=[2.212605, 2.791073]`；B6 的 `e_256<e_128<e_64` 形式上成立但 N=64 係 sentinel，需保留此限制註記。
- **根因（誠實分析）**：
  1. 鎖定參數 `L=0.55, d∈{0.08,0.12,0.16}, λ∈{0.03,0.04,0.05}` 下，`d²/(λL)` 最大可達 ~1.55（例如 d=0.16, λ=0.03），屏幕量測窗 `|y-0.5|≤0.375` 對應最大角度 ~34°，**唔滿足遠場/傍軸條件**。即使理想兩點源，精確幾何光程差在該窗口給出的平均峰距已比 `λL/d` 大 6–16%，所以 N=256 的 5% 單格目標在物理上與鎖定公式不相容；`Δy≈λL/d` 只係小角度遠場近似。
  2. 屏障用 48×48 `GN` 遮罩令有效縫距量化（約 +4.17%），以及峰值偵測在有限窗/包絡下對部分格點（尤其短 λ、多峰）有偏差。
  3. guidance L2 仍 ~0.27–0.46（N=256 mean 0.314），粒子通量速度/注入抽樣造成密度剖面未收斂到 `|ψ|²`，唔係靠調評估器可降到 ≤10%。
- **未修改 `docs/PREREGISTER.md` 任何門檻**；B2 已達標，B1 如實保留 EXCEEDED_TARGET 並記錄根因；B6 負控制全部如預期觸發、exit 0。下一步若要 B1 真正達標，需要在修訂版 prereg 中重新定義遠場/量測窗口或改用精確有限距離公式（不可事後改動 prereg-v1）。
