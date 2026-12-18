use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use machcompat::macho;
use machcompat::runner::{RunMode, run_macho};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TestDir(PathBuf);

impl TestDir {
    fn new() -> Self {
        let id = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is after the epoch")
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "machcompat-real-program-{}-{id}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create test directory");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn tool_available(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .output()
        .is_ok_and(|output| output.status.success())
}

#[test]
fn runs_program_built_with_clang_and_ld64_lld() {
    if !tool_available("clang") || !tool_available("ld64.lld") {
        eprintln!("skipping real Mach-O test: clang or ld64.lld is not installed");
        return;
    }

    let dir = TestDir::new();
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = manifest.join("Fixtures").join("Exit42.c");
    let object = dir.path().join("Exit42.o");
    let executable = dir.path().join("Exit42");

    let compile = Command::new("clang")
        .args([
            "--target=arm64-apple-macos11",
            "-nostdlib",
            "-ffreestanding",
            "-fno-stack-protector",
            "-O0",
            "-c",
        ])
        .arg(&source)
        .arg("-o")
        .arg(&object)
        .output()
        .expect("run clang");
    assert!(
        compile.status.success(),
        "clang failed:\n{}\n{}",
        String::from_utf8_lossy(&compile.stdout),
        String::from_utf8_lossy(&compile.stderr)
    );

    let link = Command::new("ld64.lld")
        .args([
            "-arch",
            "arm64",
            "-platform_version",
            "macos",
            "11.0",
            "11.0",
            "-e",
            "__start",
        ])
        .arg("-o")
        .arg(&executable)
        .arg(&object)
        .output()
        .expect("run ld64.lld");
    assert!(
        link.status.success(),
        "ld64.lld failed:\n{}\n{}",
        String::from_utf8_lossy(&link.stdout),
        String::from_utf8_lossy(&link.stderr)
    );

    let bytes = fs::read(&executable).expect("read linked Mach-O");
    let image = macho::parse(&bytes).expect("real Mach-O should parse");
    let text = image
        .segments
        .iter()
        .find(|segment| segment.name == "__TEXT")
        .expect("linked executable has __TEXT");
    assert!(image.entry >= text.vmaddr);
    assert!(image.entry < text.vmaddr + text.vmsize);

    let jit = run_macho(&bytes, RunMode::Jit).expect("run real program with JIT");
    assert_eq!(jit.exit_code, 42);

    let interpreter =
        run_macho(&bytes, RunMode::Interpreter).expect("run real program with interpreter");
    assert_eq!(interpreter.exit_code, 42);
}
