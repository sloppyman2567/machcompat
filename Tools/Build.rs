use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let submodule = manifest.join("External").join("frostjit");
    let makefile = submodule.join("Makefile");

    println!("cargo:rerun-if-changed=Tools/Build.rs");
    println!("cargo:rerun-if-changed=External/frostjit/Makefile");
    println!("cargo:rerun-if-changed=External/frostjit/frostjit.mk");

    if !makefile.is_file() {
        panic!(
            "missing FrostJIT submodule at {}; run `git submodule update --init --recursive`",
            submodule.display()
        );
    }

    let jobs = env::var("NUM_JOBS").unwrap_or_else(|_| "1".to_string());
    let status = Command::new("make")
        .arg("-C")
        .arg(&submodule)
        .arg("-j")
        .arg(&jobs)
        .arg("frostlib")
        .arg("BUILD_DIR=build/machcompat")
        .status()
        .unwrap_or_else(|error| panic!("could not run make for FrostJIT: {error}"));

    if !status.success() {
        panic!("building libfrostjit.a failed: {status}");
    }

    let library_dir = submodule.join("build").join("machcompat");
    println!("cargo:rustc-link-search=native={}", library_dir.display());
    println!("cargo:rustc-link-lib=static=frostjit");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-link-lib=dylib=pthread");
    println!("cargo:rustc-link-lib=dylib=dl");
    println!("cargo:rustc-link-lib=dylib=m");
}
