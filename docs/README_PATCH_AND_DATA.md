# README 誠實重定位補丁、引用檔與桌邊實測數據範本

本文件保存 Phase 0 對外定位草稿；實際引用檔已寫入 `CITATION.cff`，CSV 範本已寫入 `data/tabletop_double_slit.csv`。

## 1. README 定位要點（已套用至根目錄 `README.md`）

- 專案定位：可重現光物理與導引波互動沙盒＋定量數值驗證平台（Phase 0 規格見 `docs/PHYSICS_SPEC.md`）。
- 明確聲明：沙盒不是「已推翻標準物理或證明大自然存在新光力」的實驗證據；`guidance` 的 `v = J/ρ` 是速度場（m·s⁻¹），不是力（N）；新物理需要非零 `δF` 並通過 Cassini／Fermi GRB／Bell 約束。
- 統一矩陣三分法：
  - `sc5 / sc1 / sc3`：探索層展示；source-free 下 `guidance` 與 `hforce` 等價。
  - `env 7`：**Coupling Demo (gravity slot)**——只有 `hforce` 有重力項，屬架構展示，**不是**公平否證測試。
  - 公平重力偏折對決：Phase 1 B3（同一位勢 `Φ(r)` 同時給 wave 等效折射率 `n = 1 − 2Φ/c²` 與 corpuscular 牛頓加速度），尚待實作。

## 2. 引用檔（`CITATION.cff`）

已建立 `CITATION.cff`（CFF 1.2.0，version `1.0.0-draft`，date-released `2026-12-31`，license MIT）。未來發 Release 時可連動 Zenodo 取得 DOI。

## 3. 桌邊雙縫實測 CSV 範本（`data/tabletop_double_slit.csv`）

欄位：`run_id, slit_d_mm, sigma_d_mm, lambda_nm, sigma_lambda_nm, screen_L_m, sigma_L_m, fringe_dy_mm, sigma_dy_mm, num_fringes_averaged, laser_source, notes`。
目前三行 `EXAMPLE_01..03` 為**模板數值**，必須替換為真實讀數並附原始照片於 `data/photos/`。

### 量測與不確定度備忘

- 降低讀尺誤差：量連續 `M` 條亮紋總寬度 `W` 再除 `M`：`Δy = W / M`。
- 誠實計入系統誤差：市售雷射筆實際波長可與標稱差 ±5–10 nm；誤差傳遞
  `σ_Δy,tot = √(σ_Δy,meas² + (L/d · σ_λ)² + (λ/d · σ_L)² + (λL/d² · σ_d)²)`。
- 約化卡方：`χ²_red = (1/ν) Σ (Δy_i^data − Δy_i^sim)² / σ_Δy,tot,i²`；無自由擬合參數時 `ν = N`。`χ²_red ≈ 1` 表示在誤差內一致；`≫ 1` 表示模型缺項或誤差低估。
- 安全：避免直視或反射雷射入眼。
