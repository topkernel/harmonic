//! RISC-V 64位架构相关代码

pub mod interrupts;

/// 早期初始化
pub fn init_early() {
    // TODO: 实现 RISC-V 早期初始化
    // - 设置 stvec（中断向量表）
    // - 配置 CPU 寄存器
    // - 设置页表（Sv48 或 Sv39）
}

/// 暂停处理器
pub fn halt() {
    unsafe {
        core::arch::asm!("wfi", options(nostack));
    }
}
