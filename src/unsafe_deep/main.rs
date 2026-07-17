// Unsafe Deep Dive - 深入 Unsafe Rust 练习
// 练习来源：https://google.github.io/comprehensive-rust/zh-CN/
// 涵盖：Unsafe 入门、安全前置条件、内存生命周期、Pin、FFI

pub mod intro;
pub mod preconditions;
pub mod memory;
pub mod pinning;
pub mod ffi;

fn main() {
    println!("=== Unsafe Deep Dive Exercises ===\n");
    intro::run();
    preconditions::run();
    memory::run();
    pinning::run();
    ffi::run();
    println!("=== Unsafe Deep Dive Completed ===");
}
