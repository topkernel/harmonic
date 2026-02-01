use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // 只在为裸机 aarch64 目标编译时设置链接器脚本和编译汇编代码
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

        // 编译启动汇编代码
        println!("cargo:rerun-if-changed=src/start.S");
        let mut build = cc::Build::new();
        build.file("src/start.S");

        // 设置交叉编译器
        if std::env::var("HOST").unwrap() != target {
            build.compiler(String::from("aarch64-linux-gnu-gcc"));
        }

        build.compile("start");

        // 编译异常向量表
        println!("cargo:rerun-if-changed=src/vectors.S");
        let mut build_vectors = cc::Build::new();
        build_vectors.file("src/vectors.S");

        if std::env::var("HOST").unwrap() != target {
            build_vectors.compiler(String::from("aarch64-linux-gnu-gcc"));
        }

        build_vectors.compile("vectors");
    }
}
