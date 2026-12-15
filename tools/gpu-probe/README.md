# vodka-gpu-probe

Read-only Direct3D 12 probe: does this GPU and driver meet VODKA's device requirements? It needs no
game and no shader cache. It makes a device per hardware adapter, asks the same questions as
`crates/larp-gpu/src/host.rs`, and writes `vodka-gpu-probe-report.txt` beside where you run it.

It is its own Cargo root (not part of the VODKA workspace) and does not touch the runtime build.

## Run (Windows, PowerShell, from the repository root)

```powershell
.\scripts\get-runtimes.ps1 -Components D3D12          # official Agility SDK 1.620.2, hash-checked
cd tools\gpu-probe
cargo build --release
# D3D12Core.dll must sit in a D3D12 folder beside the probe exe, as for vodka.exe:
New-Item -ItemType Directory -Force target\release\D3D12 | Out-Null
Copy-Item ..\..\D3D12\D3D12Core.dll target\release\D3D12\   # path may differ: see where get-runtimes put it
.\target\release\vodka-gpu-probe.exe
```

Without that folder the loader makes no device and the probe says so.

## Reading the result

- `REQUIRED` items are what VODKA rejects an adapter for. All PASS = VODKA can create its device.
- `OPTIONAL` items lose a feature only (mesh shaders, ray tracing). Wave size and binding tier are
  README claims that the code does not enforce.
- `[INFO]` lines show UMA, DXGI budgets and how upstream VODKA and larp-amd classify an AMD card.

A pass means the driver answers. It does not prove the game runs stably.
