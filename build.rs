use std::env;
use std::path::PathBuf;
use std::process::Command;

fn find_resource_compiler() -> Option<PathBuf> {
    if let Some(rc) = env::var_os("RC") {
        let rc = PathBuf::from(rc);
        if rc.is_file() {
            return Some(rc);
        }
    }

    let sdk_root = env::var_os("WindowsSdkDir")
        .map(PathBuf::from)
        .or_else(|| env::var_os("ProgramFiles(x86)").map(PathBuf::from)?.join("Windows Kits/10").into());
    let bin_root = sdk_root?.join("bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(bin_root)
        .ok()?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    versions.sort();

    versions.into_iter().rev().find_map(|version| {
        let rc = version.join("x64").join("rc.exe");
        rc.is_file().then_some(rc)
    })
}

fn main() {
    println!("cargo:rerun-if-changed=assets/HimMoire.rc");
    println!("cargo:rerun-if-changed=assets/HimMoire.ico");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    if env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        println!("cargo:warning=The HimMoire icon resource is configured for Windows MSVC builds.");
        return;
    }

    let compiler = find_resource_compiler().unwrap_or_else(|| {
        panic!("Windows resource compiler not found; install the Windows SDK or set RC to rc.exe")
    });
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output directory"))
        .join("HimMoire.res");
    let assets = manifest.join("assets");
    let status = Command::new(&compiler)
        .args(["/nologo", "/fo"])
        .arg(&output)
        .arg("HimMoire.rc")
        .current_dir(&assets)
        .status()
        .unwrap_or_else(|error| panic!("failed to run {}: {error}", compiler.display()));

    if !status.success() {
        panic!("Windows resource compiler failed with {status}");
    }

    println!("cargo:rustc-link-arg={}", output.display());
}
