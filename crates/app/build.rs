//! Gives the Windows program its icon and the details shown in its properties.

fn main() {
    println!("cargo:rerun-if-changed=../../packaging/icon.ico");
    println!("cargo:rerun-if-changed=../../packaging/windows/tabard.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../../packaging/icon.ico").set("ProductName", "Tabard").set("FileDescription", "Tabard, a studio for arms and flags");
        res.set_manifest_file("../../packaging/windows/tabard.manifest");
        res.compile().expect("the resource compiler is missing (windres or rc.exe)");
    }
}
