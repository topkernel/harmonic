//! RISC-V 64位架构支持 crate
//!
//! 提供 RISC-V 64位架构的硬件抽象层，包括：
//! - 中断处理
//! - 内存管理接口（Sv39/Sv48）
//! - 上下文切换机制
//! - CSR（控制状态寄存器）访问

#![no_std]
#![warn(missing_docs)]

pub mod interrupts;

/// 早期初始化
///
/// # 功能
/// - 设置 stvec（中断向量表）
/// - 配置 CPU 寄存器
/// - 设置页表（Sv48 或 Sv39）
pub fn init_early() {
    // TODO: 实现 RISC-V 早期初始化
    // - 设置 stvec（中断向量表）
    // - 配置 CPU 寄存器
    // - 设置页表（Sv48 或 Sv39）
}

/// 暂停处理器
///
/// 执行 WFI（Wait For Interrupt）指令，让处理器进入低功耗状态
pub fn halt() {
    unsafe {
        core::arch::asm!("wfi", options(nostack));
    }
}
