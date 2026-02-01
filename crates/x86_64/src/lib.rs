//! x86_64 架构支持 crate
//!
//! 提供 x86_64 架构的硬件抽象层，包括：
//! - 中断处理（GDT、IDT）
//! - 内存管理接口
//! - 上下文切换机制
//! - 端口 I/O

#![no_std]
#![warn(missing_docs)]

pub mod interrupts;

/// 早期初始化
///
/// # 功能
/// - 加载 GDT（全局描述符表）
/// - 加载 IDT（中断描述符表）
/// - 设置页表
pub fn init_early() {
    // TODO: 实现 x86_64 早期初始化
    // - 加载 GDT
    // - 加载 IDT
    // - 设置页表
}

/// 暂停处理器
///
/// 执行 HLT 指令，让处理器进入低功耗状态
pub fn halt() {
    unsafe {
        core::arch::asm!("hlt", options(nostack));
    }
}
