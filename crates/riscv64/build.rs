use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // 只在为裸机 riscv64 目标编译时设置链接器脚本
    let target = env::var("TARGET").unwrap();

    if target.ends_with("unknown-none")
        || target.ends_with("unknown-none-softfloat")
        || target.ends_with("unknown-none-eabi")
    {
        let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
        let linker_script = out_dir.join("linker.ld");

        // 复制链接器脚本到输出目录
        fs::copy("src/linker.ld", &linker_script).expect("Failed to copy linker script");

        // 告诉 cargo 使用这个链接器脚本
        println!("cargo:rerun-if-changed=src/linker.ld");
        println!("cargo:rustc-link-arg=-T{}", linker_script.display());
    }
}
