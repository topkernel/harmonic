//! AArch64 架构相关代码

pub mod interrupts;
pub mod uart;

pub use uart::{UART, print, println};

/// 异常向量表
///
/// AArch64 要求异常向量表必须 16 字节对齐（2KB）
/// 每个条目有 128 字节（16 条指令，每条 8 字节）
#[unsafe(link_section = ".vectors")]
#[unsafe(export_name = "__vectors")]
static VECTORS: [u8; 0x800] = [0; 0x800];

/// 早期初始化
pub fn init_early() {
    // 1. 设置异常向量表
    set_vbar();

    // 2. 打印启动信息
    println("Harmonic OS - AArch64 Architecture");
    println("Early initialization started...");

    // 3. 配置系统控制寄存器
    // TODO: 设置 SCTLR_EL1

    // 4. 设置页表
    // TODO: 创建并启用页表映射

    println("Early initialization complete!");
}

/// 设置向量基址寄存器 (VBAR_EL1)
fn set_vbar() {
    unsafe {
        core::arch::asm!(
            "msr vbar_el1, {vbar}",
            "isb",
            vbar = in(reg) &VECTORS,
            options(nostack)
        );
    }
}

/// 暂停处理器
pub fn halt() {
    unsafe {
        core::arch::asm!("wfi", options(nostack));
    }
}
