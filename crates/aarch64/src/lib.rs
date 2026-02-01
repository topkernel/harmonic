//! AArch64 架构支持 crate
//!
//! 提供 AArch64（ARM 64位）架构的硬件抽象层，包括：
//! - UART 串口输出
//! - 中断处理
//! - 异常向量表
//! - 内存管理接口
//! - 上下文切换机制

#![no_std]
#![warn(missing_docs)]

pub mod context;
pub mod gic;
pub mod interrupts;
pub mod paging;
pub mod uart;

pub use uart::{UART, print, println};

// 导出分页管理常用类型
pub use paging::{
    VirtAddr, PhysAddr, PageTable, PageTableEntry, PageTableFlags,
    PageTableMapper, PAGE_SIZE, read_ttbr0_el1, write_ttbr0_el1,
    enable_mmu, disable_mmu,
};

// 导出上下文管理
pub use context::Context;

// 异常向量表（在 vectors.S 中实现）
//
// AArch64 要求异常向量表必须 16 字节对齐（2KB）
// 每个条目有 128 字节（16 条指令，每条 8 字节）
unsafe extern "C" {
    #[link_name = "__vectors"]
    static VECTORS: [u8; 0x800];
}

/// 异常级别（Exception Level）
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExceptionLevel {
    EL0 = 0,
    EL1 = 1,
    EL2 = 2,
    EL3 = 3,
}

/// 读取当前异常级别
pub fn get_current_el() -> ExceptionLevel {
    let current_el: u64;
    unsafe {
        core::arch::asm!(
            "mrs {el}, CurrentEL",
            "and {el}, {el}, #0xC",  // 提取位 [3:2]
            el = out(reg) current_el,
            options(nostack, nomem)
        );
    }
    // CurrentEL 的位 [3:2] 包含异常级别，需要右移2位
    match (current_el >> 2) as u8 {
        0 => ExceptionLevel::EL0,
        1 => ExceptionLevel::EL1,
        2 => ExceptionLevel::EL2,
        3 => ExceptionLevel::EL3,
        _ => unreachable!(),
    }
}

/// 早期初始化
///
/// # 功能
/// 1. 检查当前特权级（应该已在EL1）
/// 2. 设置异常向量表
/// 3. 配置系统控制寄存器
/// 4. 设置页表（TODO）
pub fn init_early() {
    // 检查当前特权级
    let current_el = get_current_el();
    if current_el != ExceptionLevel::EL1 {
        // 这不应该发生，因为汇编代码应该已经处理了EL切换
        panic!("Kernel not running at EL1! Current EL: {:?}", current_el);
    }

    // 设置异常向量表
    set_vbar();

    // 配置系统控制寄存器
    // TODO: 设置 SCTLR_EL1

    // 设置页表
    // TODO: 创建并启用页表映射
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
///
/// 执行 WFI（Wait For Interrupt）指令，让处理器进入低功耗状态
pub fn halt() {
    unsafe {
        core::arch::asm!("wfi");
    }
}
