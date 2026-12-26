# COCOMO II.2000 & COCOMO 81 Engineering Report — `nahyunworld0` (`@nahyunworld0`)

- **Repository:** https://github.com/cyberia-org/nahyunworld0
- **Web Report (GitHub Pages):** https://cyberia-org.github.io/nahyunworld0/cocomo.html
- **Reference:** [YouTube `@nahyunworld0`](https://youtube.com/@nahyunworld0)
- **Model:** COCOMO II.2000 Post-Architecture (Nominal, Classical Calibrated, AI-Tools Calibrated) & Basic COCOMO 81
- **Exchange Rate:** `85 INR = 1 USD` (loaded annual rate `$11,257.20/PM`, `152 hrs/PM`)
- **Excluded From SLOC:** `.git/`, `target/`, `pkg/`, `Cargo.lock`, `docs/COCOMO-2000-REPORT.md`, `web/cocomo.html`, binary assets (`web/assets/avatar.jpg`)

---

## 1. Source Lines of Code (SLOC) Breakdown

| Component / Language | Files | Total Lines | Blank | Comments | SLOC |
| :--- | ---: | ---: | ---: | ---: | ---: |
| Web Frontend (`web/`) | 3 | 860 | 106 | 0 | **754** |
| Rust (`crates/*`) | 2 | 337 | 31 | 10 | **296** |
| Manifests, CI & Scripts | 5 | 90 | 10 | 0 | **80** |
| Markdown Docs (`README.md`) | 1 | 27 | 7 | 0 | **20** |
| Other Config (`.gitignore`, `LICENSE`) | 2 | 23 | 4 | 0 | **19** |
| **Code, Configs & Build Subtotal** | **10** | — | — | — | **1,130** |
| **All Tracked Text Total** | **13** | — | — | — | **1,169** |

---

## 2. COCOMO II.2000 & COCOMO 81 Estimates (USD & INR)

### A. Code, Configs & Build Only ($K = 1.130$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.130 | 2.73 | 414.8 | 3.66 | 0.75 | **$30,717** | **26,10,916** |
| Basic COCOMO 81 — Semi-Detached | 1.130 | 3.44 | 522.9 | 3.85 | 0.89 | **$38,726** | **32,91,686** |
| COCOMO II.2000 — Nominal | 1.130 | 3.36 | 511.2 | 5.40 | 0.62 | **$37,857** | **32,17,859** |
| COCOMO II.2000 — Classical Calibrated | 1.130 | 1.55 | 235.1 | 4.19 | 0.37 | **$17,411** | **14,79,929** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.130 | 0.68 | 103.3 | 3.28 | 0.21 | **$7,652** | **6,50,386** |

### B. All Tracked Text ($K = 1.169$)

| Model | $K$ | Effort $E$ (PM) | Hours (@152h) | Schedule $T$ (mo) | Team $P$ | Est. Cost (USD) | Est. Cost (INR) |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Basic COCOMO 81 — Organic | 1.169 | 2.83 | 429.8 | 3.71 | 0.76 | **$31,831** | **27,05,614** |
| Basic COCOMO 81 — Semi-Detached | 1.169 | 3.57 | 543.1 | 3.90 | 0.92 | **$40,226** | **34,19,187** |
| COCOMO II.2000 — Nominal | 1.169 | 3.49 | 530.6 | 5.46 | 0.64 | **$39,296** | **33,40,198** |
| COCOMO II.2000 — Classical Calibrated | 1.169 | 1.60 | 243.4 | 4.23 | 0.38 | **$18,027** | **15,32,336** |
| COCOMO II.2000 — AI-Tools Calibrated | 1.169 | 0.70 | 106.7 | 3.31 | 0.21 | **$7,906** | **6,71,971** |

---

## 3. Executive Summary

| Key Metric | Code & Configs Only | All Tracked Text |
| :--- | ---: | ---: |
| **Codebase Size** | **1,130 SLOC** (`10` files) | **1,169 SLOC** (`13` files) |
| **COCOMO II.2000 — Nominal** | **3.36 PM** · 5.40 mo · **$37,857** (`32,17,859 INR`) | 3.49 PM · 5.46 mo · **$39,296** (`33,40,198 INR`) |
| **COCOMO II.2000 — Classical Calibrated** | **1.55 PM** · 4.19 mo · **$17,411** (`14,79,929 INR`) | 1.60 PM · 4.23 mo · **$18,027** (`15,32,336 INR`) |
| **COCOMO II.2000 — AI-Tools Calibrated** | **0.68 PM** · 3.28 mo · **$7,652** (`6,50,386 INR`) | 0.70 PM · 3.31 mo · **$7,906** (`6,71,971 INR`) |

---

## 4. Methodology & Calibration Equations

Post-Architecture equations (Boehm et al., 2000): `E = 2.94 · K^E_exp · EAF`, `T = 3.67 · E^F`, `P = E / T`, `Cost_USD = E · $11,257.20`, `Cost_INR = Cost_USD × 85`.

- **Nominal:** `ΣSF = 18.97`, `E_exp = 1.0997`, `F = 0.31794`, `EAF = 1.000000`
- **Classical Calibrated:** `ΣSF = 11.56`, `E_exp = 1.0256`, `F = 0.30312`, `EAF = 0.464095`
- **AI-Tools Calibrated:** `ΣSF = 5.22`, `E_exp = 0.9622`, `F = 0.29044`, `EAF = 0.205543` (`TOOL = Very High`)
