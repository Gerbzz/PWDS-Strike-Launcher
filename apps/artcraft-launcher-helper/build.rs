//! Windows only: load the helper's own imports from System32 only, and embed its icon and
//! version info. Nothing on other targets. A missing resource compiler is a warning unless
//! `ARTCRAFT_LAUNCHER_REQUIRE_WINRES=1` (set by the release packaging).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/branding/pwds-strike-launcher.ico");
    println!("cargo:rerun-if-env-changed=ARTCRAFT_LAUNCHER_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
        println!("cargo:rustc-link-arg-bins=/DELAYLOAD:msi.dll");
        println!("cargo:rustc-link-arg-bins=delayimp.lib");
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/branding/pwds-strike-launcher.ico")
        .set("ProductName", "PWDS Strike Launcher")
        .set("FileDescription", "PWDS Strike Launcher installer helper")
        .set("CompanyName", "PWDS")
        .set("OriginalFilename", "pwds-strike-launcher-helper.exe")
        .set("InternalName", "pwds-strike-launcher-helper");
    if let Err(e) = res.compile() {
        if std::env::var_os("ARTCRAFT_LAUNCHER_REQUIRE_WINRES").is_some() {
            println!("cargo:warning=embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=artcraft-launcher-helper.exe built without icon/version resources: {e}");
    }
}
