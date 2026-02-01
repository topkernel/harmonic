//! AArch64 上下文切换
//!
//! 实现进程/线程的上下文保存和恢复
//!
//! ## AArch64 上下文
//!
//! 需要保存的状态：
//! - 通用寄存器：x0-x30 (x29 是 FP，x30 是 LR)
//! - 程序计数器：elr_el1
//! - 处理器状态：spsr_el1
//! - 用户态栈指针：sp_el0

use core::arch::asm;

/// AArch64 上下文结构
///
/// 按照 AArch64 过程调用标准保存寄存器
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Context {
    /// 通用寄存器 x0-x30 (31 个寄存器)
    x: [usize; 31],

    /// 保存的内核栈指针 SP
    sp: usize,

    /// 用户态栈指针
    sp_el0: usize,

    /// 异常链接寄存器 (程序计数器)
    elr_el1: usize,

    /// 保存的程序状态
    spsr_el1: usize,
}

impl Context {
    /// 创建新的上下文
    ///
    /// # 参数
    /// - `entry_point`: 入口地址
    /// - `stack_top`: 栈顶地址
    /// - `arg`: 传递给新线程的参数
    pub const fn new(entry_point: usize, stack_top: usize, arg: usize) -> Self {
        // 初始化所有通用寄存器为 0
        let mut x = [0usize; 31];
        x[0] = arg; // x0 作为第一个参数寄存器

        Self {
            x,
            sp: stack_top, // 内核栈指针
            sp_el0: stack_top, // 用户态栈指针（初始值可以与内核栈相同）
            elr_el1: entry_point, // 程序入口点
            spsr_el1: 0, // 初始 P 状态（用户态，AArch64）
        }
    }

    /// 创建内核线程上下文
    ///
    /// # 参数
    /// - `entry_point`: 入口地址
    /// - `stack_top`: 栈顶地址
    /// - `arg`: 传递给新线程的参数
    pub const fn new_kernel(entry_point: usize, stack_top: usize, arg: usize) -> Self {
        let mut x = [0usize; 31];
        x[0] = arg;

        Self {
            x,
            sp: stack_top,
            sp_el0: stack_top,
            elr_el1: entry_point,
            spsr_el1: 0x305, // EL1h, IRQ/FIQ 掩码, AArch64
        }
    }

    /// 创建用户态进程上下文
    ///
    /// # 参数
    /// - `entry_point`: 用户态入口地址
    /// - `kernel_stack_top`: 内核栈顶
    /// - `user_stack_top`: 用户栈顶
    pub const fn new_user(entry_point: usize, kernel_stack_top: usize, user_stack_top: usize) -> Self {
        let x = [0usize; 31];

        Self {
            x,
            sp: kernel_stack_top,
            sp_el0: user_stack_top,
            elr_el1: entry_point,
            spsr_el1: 0x300, // EL0h, IRQ/FIQ 掩码, AArch64 (用户态)
        }
    }

    /// 返回指向上下文的指针
    pub fn as_ptr(&mut self) -> *mut Self {
        self as *mut _
    }
}

/// 上下文切换到指定上下文
///
/// # Safety
///
/// - `current` 必须是当前有效的上下文指针
/// - `next` 必须是目标有效的上下文指针
///
/// 此函数会：
/// 1. 保存当前上下文到 `current`
/// 2. 从 `next` 恢复上下文
/// 3. 跳转到新上下文的执行点
#[inline]
pub unsafe fn switch(current: *mut Context, next: *const Context) -> ! {
    // 保存 callee-saved 寄存器 (x19-x29, SP) 和系统寄存器
    unsafe {
        asm!(
        "
        // 保存当前栈指针
        mov x10, sp
        str x10, [x0, #248]

        // 保存 callee-saved 寄存器
        stp x19, x20, [x0, #152]
        stp x21, x22, [x0, #168]
        stp x23, x24, [x0, #184]
        stp x25, x26, [x0, #200]
        stp x27, x28, [x0, #216]
        stp x29, x30, [x0, #232]

        // 保存 sp_el0, elr_el1, spsr_el1
        mrs x11, sp_el0
        mrs x12, elr_el1
        mrs x13, spsr_el1
        stp x11, x12, [x0, #256]
        str x13, [x0, #272]

        // 恢复下一个上下文
        // 恢复 sp_el0, elr_el1, spsr_el1
        ldp x11, x12, [x1, #256]
        ldr x13, [x1, #272]
        msr sp_el0, x11
        msr elr_el1, x12
        msr spsr_el1, x13

        // 恢复 callee-saved 寄存器
        ldp x19, x20, [x1, #152]
        ldp x21, x22, [x1, #168]
        ldp x23, x24, [x1, #184]
        ldp x25, x26, [x1, #200]
        ldp x27, x28, [x1, #216]
        ldp x29, x30, [x1, #232]

        // 恢复栈指针并返回
        ldr x10, [x1, #248]
        mov sp, x10

        // 跳转到新上下文
        eret
        ",
        options(noreturn, nostack, nomem)
    );
    }

    unreachable!()
}

/// 保存当前上下文并返回
///
/// 这在 fork 等系统调用中使用，需要保存父进程的上下文
///
/// # Safety
/// - `ctx` 必须是有效的上下文指针
#[inline]
pub unsafe fn save_current(ctx: *mut Context) {
    unsafe {
        asm!(
        "
        // 保存栈指针
        mov x10, sp
        str x10, [x0, #248]

        // 保存所有通用寄存器（包括 x0-x18，因为我们需要完整状态）
        stp x0, x1, [x2, #0]
        stp x2, x3, [x2, #16]
        stp x4, x5, [x2, #32]
        stp x6, x7, [x2, #48]
        stp x8, x9, [x2, #64]
        stp x10, x11, [x2, #80]
        stp x12, x13, [x2, #96]
        stp x14, x15, [x2, #112]
        stp x16, x17, [x2, #128]
        stp x18, x19, [x2, #144]
        stp x20, x21, [x2, #160]
        stp x22, x23, [x2, #176]
        stp x24, x25, [x2, #192]
        stp x26, x27, [x2, #208]
        stp x28, x29, [x2, #224]
        str x30, [x2, #240]

        // 保存 sp_el0, elr_el1, spsr_el1
        mrs x10, sp_el0
        mrs x11, elr_el1
        mrs x12, spsr_el1
        stp x10, x11, [x2, #256]
        str x12, [x2, #272]
        ",
        options(nostack, nomem)
    );
    }
}

/// 初始化上下文的栈指针
///
/// # Safety
/// - `ctx` 必须是有效的上下文指针
#[inline]
pub unsafe fn init_sp(ctx: *mut Context, sp: usize) {
    unsafe {
        (*ctx).sp = sp;
    }
}

/// 获取上下文的程序计数器
///
/// # Safety
/// - `ctx` 必须是有效的上下文指针
#[inline]
pub unsafe fn get_pc(ctx: *const Context) -> usize {
    unsafe {
        (*ctx).elr_el1
    }
}

/// 设置上下文的程序计数器
///
/// # Safety
/// - `ctx` 必须是有效的上下文指针
#[inline]
pub unsafe fn set_pc(ctx: *mut Context, pc: usize) {
    unsafe {
        (*ctx).elr_el1 = pc;
    }
}

/// 获取上下文的栈指针
///
/// # Safety
/// - `ctx` 必须是有效的上下文指针
#[inline]
pub unsafe fn get_sp(ctx: *const Context) -> usize {
    unsafe {
        (*ctx).sp
    }
}

/// 设置上下文的栈指针
///
/// # Safety
/// - `ctx` 必须是有效的上下文指针
#[inline]
pub unsafe fn set_sp(ctx: *mut Context, sp: usize) {
    unsafe {
        (*ctx).sp = sp;
    }
}

/// 初始化线程栈
///
/// 在栈上设置好初始状态，使得第一次 switch 到该线程时能正确执行
///
/// # 参数
/// - `stack_top`: 栈顶地址
/// - `entry_point`: 入口地址
/// - `arg`: 传递给线程函数的参数
///
/// # Safety
/// - `stack_top` 必须是有效的可写内存地址
pub unsafe fn init_thread_stack(stack_top: usize, entry_point: usize, arg: usize) -> Context {
    let mut ctx = Context::new(entry_point, stack_top, arg);

    // 在栈上伪造一个返回地址，使得线程函数退出时能被捕获
    let sp = stack_top - 16;
    let return_addr_ptr = sp as *mut usize;
    unsafe {
        *return_addr_ptr = entry_point;
    }

    ctx.sp = sp; // 设置 SP

    ctx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_size() {
        // 确保 Context 大小合理 (35 个 usize: x[31] + sp + sp_el0 + elr_el1 + spsr_el1)
        assert_eq!(core::mem::size_of::<Context>(), 35 * 8);
    }

    #[test]
    fn test_context_new() {
        let stack = [0u8; 4096];
        let stack_top = &stack as *const _ as usize + 4096;

        let ctx = Context::new(0x1000, stack_top, 42);

        assert_eq!(ctx.x[0], 42); // 参数
        assert_eq!(ctx.sp_el0, stack_top);
        assert_eq!(ctx.elr_el1, 0x1000); // 入口点
    }
}
