// Same exports VODKA's `apps/larp/build.rs` makes, so the D3D12 loader reads the Agility SDK
// from `.\D3D12\` beside the exe exactly as VODKA does.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKVersion,DATA");
        println!("cargo:rustc-link-arg-bins=/EXPORT:D3D12SDKPath,DATA");
    }
}
