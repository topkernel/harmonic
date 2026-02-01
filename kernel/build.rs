//! 内核构建脚本

use std::env;

fn main() {
    let target = env::var("TARGET").unwrap();

    // 对支持的架构目标设置链接器脚本
    let linker_script = match target.as_str() {
        // x86_64 裸机目标
        "x86_64-unknown-none" | "x86_64-unknown-none-elf2" => {
            "../crates/x86_64/src/linker.ld"
        }
        // AArch64 裸机目标
        "aarch64-unknown-none" | "aarch64-unknown-none-softfloat" => {
            "../crates/aarch64/src/linker.ld"
        }
        // RISC-V 目标
        "riscv64gc-unknown-none" => "../crates/riscv64/src/linker.ld",
        _ => {
            // 主机系统构建，不设置链接器脚本
            return;
        }
    };

    // 获取工作目录以生成绝对路径
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let linker_script_absolute = format!("{}/{}", manifest_dir, linker_script);

    println!("cargo:rerun-if-changed={}", linker_script_absolute);
    println!("cargo:rustc-link-arg=-T{}", linker_script_absolute);
}
