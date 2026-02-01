//! x86_64 中断处理

/// 启用中断
#[inline]
pub fn enable() {
    unsafe {
        core::arch::asm!("sti", options(nostack));
    }
}

/// 禁用中断
#[inline]
pub fn disable() {
    unsafe {
        core::arch::asm!("cli", options(nostack));
    }
}
