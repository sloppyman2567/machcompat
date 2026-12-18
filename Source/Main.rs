use std::env;
use std::fs;
use std::process::ExitCode;

use machcompat::runner::{RunMode, run_macho};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let path = match (args.next(), args.next()) {
        (Some(path), None) => path,
        _ => {
            eprintln!("usage: machcompat <mach-o-file>");
            return ExitCode::from(64);
        }
    };

    if matches!(path.to_str(), Some("--version" | "-V")) {
        println!("machcompat {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!(
                "machcompat: cannot read {}: {error}",
                path.to_string_lossy()
            );
            return ExitCode::from(1);
        }
    };

    match run_macho(&bytes, RunMode::Jit) {
        Ok(result) => ExitCode::from((result.exit_code & 0xff) as u8),
        Err(error) => {
            eprintln!("machcompat: {}: {error}", path.to_string_lossy());
            ExitCode::from(1)
        }
    }
}
