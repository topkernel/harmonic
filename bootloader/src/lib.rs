//! Harmonic 引导加载器
//!
//! 纯 Rust 实现的引导加载器，负责在内核启动前进行硬件初始化

#![no_std]
#![warn(missing_docs)]

/// 引导加载器入口
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // TODO: 实现引导流程
    // 1. 早期控制台初始化
    // 2. 内存检测
    // 3. 加载内核到内存
    // 4. 设置页表
    // 5. 跳转到内核

    loop {}
}
