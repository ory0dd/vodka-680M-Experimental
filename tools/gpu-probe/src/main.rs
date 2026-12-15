//! Read-only D3D12 capability probe for VODKA. No game, no shaders, no files except the report.
//!
//! For every hardware adapter it creates a device, asks the questions VODKA asks (and a few it
//! only assumes), builds one command list the way VODKA's enhanced-barrier check does, and
//! prints PASS/FAIL per item. REQUIRED = VODKA rejects the adapter without it
//! (`larp-gpu/src/host.rs` `checked_device`, `enhanced_barriers`). OPTIONAL = a feature is lost,
//! not the adapter. A pass proves the device answers; it does not prove the game runs stably.

#[cfg(not(windows))]
fn main() {
    eprintln!("vodka-gpu-probe only runs on Windows.");
    std::process::exit(2);
}

/// The two exports VODKA's `apps/larp/src/agility.rs` makes: the loader then takes
/// `D3D12Core.dll` 1.620.x from `.\D3D12\` beside this exe instead of the system's runtime.
#[cfg(windows)]
mod agility {
    #[unsafe(no_mangle)]
    #[used]
    pub static D3D12SDKVersion: u32 = 620;

    #[repr(transparent)]
    pub struct Path(*const u8);
    // SAFETY: it points to a constant.
    unsafe impl Sync for Path {}

    #[unsafe(no_mangle)]
    #[used]
    pub static D3D12SDKPath: Path = Path(c".\\D3D12\\".as_ptr().cast());
}

#[cfg(windows)]
fn main() {
    std::process::exit(probe::run());
}

#[cfg(windows)]
mod probe {
    use std::fmt::Write as _;
    use windows::Win32::Graphics::Direct3D::*;
    use windows::Win32::Graphics::Direct3D12::*;
    use windows::Win32::Graphics::Dxgi::*;
    use windows::core::Interface;

    const REPORT: &str = "vodka-gpu-probe-report.txt";

    struct Report(String);
    impl Report {
        fn line(&mut self, text: impl AsRef<str>) {
            println!("{}", text.as_ref());
            let _ = writeln!(self.0, "{}", text.as_ref());
        }
    }

    /// `Some(true)` pass, `Some(false)` fail, `None` could not be asked.
    fn mark(ok: Option<bool>) -> &'static str {
        match ok {
            Some(true) => "PASS",
            Some(false) => "FAIL",
            None => "N/A ",
        }
    }

    fn query<T: Default>(device: &ID3D12Device, feature: D3D12_FEATURE) -> Option<T> {
        let mut data = T::default();
        // SAFETY: the driver writes a `T` of the stated size.
        unsafe { device.CheckFeatureSupport(feature, (&raw mut data).cast(), size_of::<T>() as u32) }
            .ok()
            .map(|()| data)
    }

    /// RX 6000 by PCI id, as upstream VODKA decides it (`larp-shader/src/emit/mod.rs`
    /// `rdna2_device`). APU RDNA 2 graphics are deliberately not counted there.
    fn upstream_rdna2(device_id: u32) -> bool {
        device_id != 0x73F0 && matches!(device_id, 0x73A0..=0x73FF | 0x7420..=0x743F)
    }

    /// The discrete Navi ids in larp-amd's table (`amdgen.rs`); anything else is "not in the table".
    fn larp_amd_known(device_id: u32) -> bool {
        matches!(device_id, 0x7310..=0x737F | 0x73A0..=0x73FF | 0x7420..=0x743F | 0x7440..=0x749F | 0x7500..=0x75FF)
    }

    pub fn run() -> i32 {
        let mut r = Report(String::new());
        r.line(format!("vodka-gpu-probe {} (read-only)", env!("CARGO_PKG_VERSION")));
        let core = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.join("D3D12").join("D3D12Core.dll")))
            .is_some_and(|p| p.exists());
        r.line(format!(
            "Agility SDK 1.620 runtime (.\\D3D12\\D3D12Core.dll beside this exe): {}",
            if core { "found" } else { "MISSING: no device can be made; run scripts\\get-runtimes.ps1 -Components D3D12 and copy the D3D12 folder here" }
        ));

        // SAFETY: plain factory creation.
        let factory = match unsafe { CreateDXGIFactory2::<IDXGIFactory4>(DXGI_CREATE_FACTORY_FLAGS(0)) } {
            Ok(f) => f,
            Err(e) => {
                r.line(format!("CreateDXGIFactory2 failed: {e}"));
                return 1;
            }
        };

        let mut any_ready = false;
        let mut seen = 0;
        for index in 0.. {
            // SAFETY: enumeration of this factory's adapters.
            let Ok(adapter) = (unsafe { factory.EnumAdapters1(index) }) else { break };
            seen += 1;
            any_ready |= adapter_report(&mut r, index, &adapter);
        }
        r.line("");
        r.line(format!(
            "SUMMARY: {seen} adapter(s); at least one meets every REQUIRED item: {}",
            if any_ready { "YES" } else { "NO" }
        ));
        r.line("This shows what the device and driver report. It does not prove stability in the game.");
        match std::fs::write(REPORT, &r.0) {
            Ok(()) => println!("Report saved: {REPORT}"),
            Err(e) => println!("Could not save {REPORT}: {e}"),
        }
        if any_ready { 0 } else { 1 }
    }

    /// Prints one adapter; true if it meets every REQUIRED item.
    fn adapter_report(r: &mut Report, index: u32, adapter: &IDXGIAdapter1) -> bool {
        // SAFETY: a live adapter.
        let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
            r.line(format!("\n[{index}] GetDesc1 failed"));
            return false;
        };
        let name = String::from_utf16_lossy(&desc.Description);
        let name = name.trim_end_matches('\0');
        let software = desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0;
        r.line(format!("\n=== Adapter {index}: {name} ==="));
        r.line(format!(
            "vendor {:#06x} device {:#06x} revision {} | DXGI dedicated {} MiB, dedicated system {} MiB, shared system {} MiB{}",
            desc.VendorId,
            desc.DeviceId,
            desc.Revision,
            desc.DedicatedVideoMemory >> 20,
            desc.DedicatedSystemMemory >> 20,
            desc.SharedSystemMemory >> 20,
            if software { " | SOFTWARE adapter (VODKA skips it)" } else { "" }
        ));
        // SAFETY: a live adapter.
        if let Ok(umd) = unsafe { adapter.CheckInterfaceSupport(&IDXGIDevice::IID) } {
            let v = umd as u64;
            r.line(format!(
                "user-mode driver version {}.{}.{}.{}",
                v >> 48,
                (v >> 32) & 0xffff,
                (v >> 16) & 0xffff,
                v & 0xffff
            ));
        }
        if software || (desc.VendorId, desc.DeviceId) == (0x1414, 0x8c) {
            return false;
        }

        let mut device: Option<ID3D12Device> = None;
        // SAFETY: a hardware adapter and an out pointer.
        if let Err(e) = unsafe { D3D12CreateDevice(adapter, D3D_FEATURE_LEVEL_12_0, &mut device) } {
            r.line(format!("[FAIL] REQUIRED  feature level 12.0 device: {e}"));
            return false;
        }
        let Some(device) = device else { return false };
        let mut required_ok = true;
        let mut req = |r: &mut Report, what: &str, ok: Option<bool>, detail: String| {
            required_ok &= ok == Some(true);
            r.line(format!("[{}] REQUIRED  {what}{}", mark(ok), if detail.is_empty() { String::new() } else { format!(": {detail}") }));
        };
        req(r, "feature level 12.0 device", Some(true), String::new());

        // Shader model: highest the driver reports (the runtime tells it the highest it knows).
        let sm = [0x69, 0x68, 0x67, 0x66, 0x65, 0x64, 0x63, 0x62, 0x61, 0x60].into_iter().find_map(|c| {
            let mut s = D3D12_FEATURE_DATA_SHADER_MODEL { HighestShaderModel: D3D_SHADER_MODEL(c) };
            // SAFETY: writes the structure.
            unsafe { device.CheckFeatureSupport(D3D12_FEATURE_SHADER_MODEL, (&raw mut s).cast(), size_of_val(&s) as u32) }
                .ok()
                .map(|()| s.HighestShaderModel.0)
        });
        req(r, "shader model 6.6 or higher", sm.map(|v| v >= 0x66), sm.map_or("not reported".into(), |v| format!("highest {}.{}", v >> 4, v & 0xf)));

        // Enhanced barriers, as VODKA checks them: the flag, ID3D12Device10, and a command list 7.
        let o12 = query::<D3D12_FEATURE_DATA_D3D12_OPTIONS12>(&device, D3D12_FEATURE_D3D12_OPTIONS12);
        req(r, "enhanced barriers flag (OPTIONS12)", o12.map(|o| o.EnhancedBarriersSupported.as_bool()), String::new());
        let dev10 = device.cast::<ID3D12Device10>();
        req(r, "ID3D12Device10", Some(dev10.is_ok()), dev10.as_ref().err().map(|e| e.to_string()).unwrap_or_default());
        // SAFETY: a live device; the allocator and list are dropped at once.
        let list7 = unsafe {
            device
                .CreateCommandAllocator::<ID3D12CommandAllocator>(D3D12_COMMAND_LIST_TYPE_DIRECT)
                .and_then(|a| device.CreateCommandList::<_, _, ID3D12GraphicsCommandList>(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &a, None::<&ID3D12PipelineState>))
                .and_then(|l| l.cast::<ID3D12GraphicsCommandList7>().map(drop))
        };
        req(r, "ID3D12GraphicsCommandList7", Some(list7.is_ok()), list7.err().map(|e| e.to_string()).unwrap_or_default());

        let opt = |r: &mut Report, what: &str, ok: Option<bool>, detail: String| {
            r.line(format!("[{}] OPTIONAL  {what}{}", mark(ok), if detail.is_empty() { String::new() } else { format!(": {detail}") }));
        };
        let o7 = query::<D3D12_FEATURE_DATA_D3D12_OPTIONS7>(&device, D3D12_FEATURE_D3D12_OPTIONS7);
        opt(r, "mesh shaders (pipelines using them are refused without)", o7.map(|o| o.MeshShaderTier != D3D12_MESH_SHADER_TIER_NOT_SUPPORTED), o7.map_or(String::new(), |o| format!("tier value {}", o.MeshShaderTier.0)));
        let o5 = query::<D3D12_FEATURE_DATA_D3D12_OPTIONS5>(&device, D3D12_FEATURE_D3D12_OPTIONS5);
        opt(r, "DXR ray tracing (ray tracing is lost without)", o5.map(|o| o.RaytracingTier.0 >= 10), o5.map_or(String::new(), |o| format!("tier {}.{}", o.RaytracingTier.0 / 10, o.RaytracingTier.0 % 10)));
        let o1 = query::<D3D12_FEATURE_DATA_D3D12_OPTIONS1>(&device, D3D12_FEATURE_D3D12_OPTIONS1);
        opt(r, "wave ops, lanes including 32 (README claim, not enforced in code)", o1.map(|o| o.WaveOps.as_bool() && o.WaveLaneCountMin <= 32 && o.WaveLaneCountMax >= 32), o1.map_or(String::new(), |o| format!("min {} max {}", o.WaveLaneCountMin, o.WaveLaneCountMax)));
        let o0 = query::<D3D12_FEATURE_DATA_D3D12_OPTIONS>(&device, D3D12_FEATURE_D3D12_OPTIONS);
        opt(r, "resource binding tier 3 (README claim, not enforced in code)", o0.map(|o| o.ResourceBindingTier.0 >= 3), o0.map_or(String::new(), |o| format!("tier {}; tiled resources tier {}", o.ResourceBindingTier.0, o.TiledResourcesTier.0)));

        // OPTIONS22 (feature id 65): BOOL reorder, BOOL CreateByteOffsetViewsSupported, UINT, UINT.
        let mut o22 = [0i32; 4];
        // SAFETY: writes four dwords, as larp-amd's byteviews.rs does.
        let asked = unsafe { device.CheckFeatureSupport(D3D12_FEATURE(65), o22.as_mut_ptr().cast(), size_of_val(&o22) as u32) };
        let byte_views = asked.is_ok() && o22[1] != 0;
        opt(r, "byte-offset buffer views (OPTIONS22; used by larp-amd, absent in upstream VODKA)", asked.ok().map(|()| byte_views), String::new());

        // Memory.
        let arch = query::<D3D12_FEATURE_DATA_ARCHITECTURE1>(&device, D3D12_FEATURE_ARCHITECTURE1);
        if let Some(a) = arch {
            r.line(format!(
                "[INFO] UMA {} | cache-coherent UMA {} | isolated MMU {}",
                a.UMA.as_bool(),
                a.CacheCoherentUMA.as_bool(),
                a.IsolatedMMU.as_bool()
            ));
        }
        if let Ok(a3) = adapter.cast::<IDXGIAdapter3>() {
            for (label, group) in [("LOCAL    ", DXGI_MEMORY_SEGMENT_GROUP_LOCAL), ("NON_LOCAL", DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL)] {
                let mut m = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
                // SAFETY: fills our structure.
                if unsafe { a3.QueryVideoMemoryInfo(0, group, &mut m) }.is_ok() {
                    r.line(format!(
                        "[INFO] DXGI {label} budget {} MiB, in use {} MiB",
                        m.Budget >> 20,
                        m.CurrentUsage >> 20
                    ));
                }
            }
        }

        // How VODKA variants would classify this card (decides which AMD workarounds apply).
        if desc.VendorId == 0x1002 {
            let up = upstream_rdna2(desc.DeviceId);
            let known = larp_amd_known(desc.DeviceId);
            r.line(format!("[INFO] upstream VODKA treats this card as RDNA 2 (rdna2 flag): {up}"));
            r.line(format!(
                "[INFO] larp-amd: id in its discrete table: {known}; RX 6000 workarounds by its driver rule (no byte-offset views, id unknown): {}",
                !known && !byte_views
            ));
        }
        r.line(format!("=> adapter {index} meets every REQUIRED item: {required_ok}"));
        required_ok
    }
}
