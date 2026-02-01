//! x86_64 架构相关代码

pub mod interrupts;

/// 早期初始化
pub fn init_early() {
    // TODO: 实现 x86_64 早期初始化
    // - 加载 GDT
    // - 加载 IDT
    // - 设置页表
}

/// 暂停处理器
pub fn halt() {
    unsafe {
        core::arch::asm!("hlt", options(nostack));
    }
}
