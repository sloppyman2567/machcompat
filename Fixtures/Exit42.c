// Real ARM64 Mach-O test program for Tests/RealProgram.rs.
// It uses only the Darwin exit syscall and has no libc imports.

__attribute__((noinline)) static int add(int left, int right) {
    return left + right;
}

__attribute__((noreturn)) void _start(void) {
    int value = 40;
    value = add(value, 2);

    register long code __asm__("x0") = value;
    register long syscall __asm__("x16") = 1;
    __asm__ volatile("svc #0x80" : : "r"(code), "r"(syscall) : "memory");
    __builtin_unreachable();
}
