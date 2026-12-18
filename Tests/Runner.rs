#[path = "Support/mod.rs"]
mod support;

use machcompat::runner::{RunMode, run_macho};

fn exit_program(exit_code: u16) -> Vec<u8> {
    let code = [
        support::movz_x(0, exit_code),
        support::movz_x(16, 1),
        support::svc(0x80),
    ];
    support::minimal_macho(&code)
}

#[test]
fn runs_minimal_program_with_jit() {
    let bytes = exit_program(42);
    let result = run_macho(&bytes, RunMode::Jit).expect("program should exit cleanly");
    assert_eq!(result.exit_code, 42);
}

#[test]
fn runs_minimal_program_with_interpreter() {
    let bytes = exit_program(7);
    let result = run_macho(&bytes, RunMode::Interpreter).expect("program should exit cleanly");
    assert_eq!(result.exit_code, 7);
}

#[test]
fn reports_unsupported_syscall() {
    let code = [support::movz_x(16, 2), support::svc(0x80)];
    let bytes = support::minimal_macho(&code);
    let error = run_macho(&bytes, RunMode::Jit).expect_err("unknown syscall must fail");
    assert!(error.to_string().contains("unsupported Darwin syscall 2"));
}
