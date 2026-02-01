//! RISC-V 中断处理

/// 启用中断
#[inline]
pub fn enable() {
    unsafe {
        core::arch::asm!("csrsi mstatus, 8", options(nostack));
    }
}

/// 禁用中断
#[inline]
pub fn disable() {
    unsafe {
        core::arch::asm!("csrci mstatus, 8", options(nostack));
    }
}
