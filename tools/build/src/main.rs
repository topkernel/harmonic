//! Harmonic 构建工具
//!
//! 用于构建 Harmonic OS 内核和引导镜像

use anyhow::Result;
use clap::Parser;

#[derive(Parser)]
struct BuildOptions {
    /// 目标架构
    #[arg(long)]
    target: String,

    /// 启用的 features
    #[arg(long)]
    features: Vec<String>,

    /// 输出目录
    #[arg(long)]
    output: Option<String>,
}

fn main() -> Result<()> {
    let opts = BuildOptions::parse();

    println!("Building Harmonic OS for {}", opts.target);

    // 1. 编译内核
    compile_kernel(&opts)?;

    // 2. 构建文件系统镜像
    build_filesystem(&opts)?;

    // 3. 生成引导镜像
    create_boot_image(&opts)?;

    println!("Build complete!");
    Ok(())
}

fn compile_kernel(_opts: &BuildOptions) -> Result<()> {
    println!("Compiling kernel...");
    // TODO: 调用 cargo 编译内核
    Ok(())
}

fn build_filesystem(_opts: &BuildOptions) -> Result<()> {
    println!("Building filesystem...");
    // TODO: 构建初始文件系统镜像
    Ok(())
}

fn create_boot_image(_opts: &BuildOptions) -> Result<()> {
    println!("Creating boot image...");
    // TODO: 生成可引导的磁盘镜像
    Ok(())
}
