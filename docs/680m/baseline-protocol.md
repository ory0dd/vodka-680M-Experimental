# 680M baseline protocol (Phase B)

Goal: a reproducible baseline of unmodified VODKA on the Radeon 680M, to compare any
experimental change against. Native FPS only: frame generation OFF for every baseline run.

## Fixed conditions (write them down and never change them between runs)

- Same build (`baseline` branch commit), same `shader-replace`, same cache state (warm; do not delete caches).
- Same game build (1.0.2.1), same save, same route/scene, same resolution, same upscaler setting
  (FSR as README suggests for AMD; frame generator off).
- Same power mode: plugged in, same Windows power plan, same TDP profile on the device. Note it.
- Same driver version. Close overlays and other apps. Do not disable Defender.
- Warm-up 60 s, then measure 180 s. Repeat 3 runs; report median and spread.

## What to capture and with what

| Metric | Source |
|---|---|
| FPS avg, 1% low, frametime | PresentMon (official Intel project), target process `vodka.exe` |
| GPU dedicated/shared memory, RAM, commit, CPU, GPU 3D load | `scripts/680m/log-metrics.ps1` |
| Layer's own memory view (budget, usage, streaming pressure) | VODKA log with `LARP_MEM_LOG=1`; the F9 overlay (not a benchmark source by itself) |
| Temperature, CPU/GPU clocks, power | HWiNFO sensor log (CSV) |
| Crashes, graphical glitches | Note run, time and what is visible; keep the VODKA log and Windows Event Viewer entry |

Frame generation inflates presented FPS. If it is ever on, report native rendered FPS separately.

## Before the first run

1. `scripts/680m/collect-system-info.ps1` and save the output with the results.
2. Run `.\scripts\check.ps1 -Scope Runtime` and keep the output (it prints UMA / cache-coherent UMA
   / DXR / mesh shader support for the real adapter via `amd_test_device`).
3. In the first VODKA log, record the "host device: selected hardware adapter" line
   (`vram_mib`, `rdna2`) and the "card memory" lines. These show how VODKA sees the 680M.

## Results sheet (one row per run)

`label, commit, date, scene, driver, power mode, fps_avg, fps_1pct_low, frametime_p99_ms,
gpu_dedicated_mb_max, gpu_shared_mb_max, ram_commit_mb_max, temp_max_c, gpu_clock_avg, crashes, notes`

Only numbers that were measured go in this sheet. No estimates.
