//! 系统调用处理
//!
//! 提供架构无关的系统调用接口定义和调用约定

/// 系统调用号寄存器 (x8)
pub const SYSCALL_NR: usize = 8;

/// 系统调用返回值寄存器 (x0)
pub const SYSCALL_RET: usize = 0;

/// 系统调用参数寄存器 (x0-x6)
pub const SYSCALL_ARG0: usize = 0;
pub const SYSCALL_ARG1: usize = 1;
pub const SYSCALL_ARG2: usize = 2;
pub const SYSCALL_ARG3: usize = 3;
pub const SYSCALL_ARG4: usize = 4;
pub const SYSCALL_ARG5: usize = 5;
pub const SYSCALL_ARG6: usize = 6;

/// 系统调用处理器trait
///
/// 实现此 trait 来处理特定的系统调用
pub trait SyscallHandler {
    /// 处理系统调用
    ///
    /// # 参数
    /// - `nr`: 系统调用号
    /// - `args`: 参数数组 (最多 6 个)
    ///
    /// # 返回值
    /// 返回系统调用结果，错误码在返回值的负数部分
    fn handle_syscall(&self, nr: usize, args: &[usize; 6]) -> isize;
}

/// 全局系统调用处理器
static mut SYSCALL_HANDLER: Option<&'static dyn SyscallHandler> = None;

/// 注册系统调用处理器
pub fn register_syscall_handler(handler: &'static dyn SyscallHandler) {
    unsafe {
        let handler_ptr = core::ptr::addr_of_mut!(SYSCALL_HANDLER);
        *handler_ptr = Some(handler);
    }
}

/// 处理系统调用异常
///
/// 这是异常处理框架的一部分，专门处理来自用户态的系统调用
///
/// # Safety
/// 必须在同步异常上下文中调用
pub unsafe fn handle_syscall_exception(esr: u64, far: u64) {
    // ESR_EL1 的 EC 字段 (位 [5:0]) 表示异常原因
    // 0x15 = SVC 指令执行 (从 AArch64)
    let ec = (esr >> 26) & 0x3F;

    if ec != 0x15 {
        // 不是系统调用，使用通用异常处理
        log::error!("[SYSCALL] Unknown exception - not SVC");
        // TODO: 调用通用异常处理器
        return;
    }

    // ISS 字段 (位 [15:0]) 包含 SVC 立即数（通常不使用）
    let _iss = esr & 0xFFFF;

    // 读取系统调用号和参数
    // 这些寄存器值需要在异常上下文中读取
    let (nr, args) = read_syscall_registers();

    // 打印调试信息
    log::debug!("[SYSCALL] System call invoked");

    // 调用注册的处理器（使用原始指针访问）
    let result = {
        let handler_ptr = core::ptr::addr_of!(SYSCALL_HANDLER);
        if let Some(handler) = *handler_ptr {
            handler.handle_syscall(nr, &args)
        } else {
            log::error!("[SYSCALL] No syscall handler registered");
            -1 // 返回错误
        }
    };

    // 设置返回值到 x0
    write_syscall_return(result as usize);

    // 打印返回值
    log::debug!("[SYSCALL] System call completed");
}

/// 读取系统调用寄存器
///
/// # Safety
/// 必须在异常上下文中调用
#[inline]
unsafe fn read_syscall_registers() -> (usize, [usize; 6]) {
    let nr: usize;
    let arg0: usize;
    let arg1: usize;
    let arg2: usize;
    let arg3: usize;
    let arg4: usize;
    let arg5: usize;

    core::arch::asm!(
        "mov {nr}, x8",
        "mov {arg0}, x0",
        "mov {arg1}, x1",
        "mov {arg2}, x2",
        "mov {arg3}, x3",
        "mov {arg4}, x4",
        "mov {arg5}, x5",
        nr = out(reg) nr,
        arg0 = out(reg) arg0,
        arg1 = out(reg) arg1,
        arg2 = out(reg) arg2,
        arg3 = out(reg) arg3,
        arg4 = out(reg) arg4,
        arg5 = out(reg) arg5,
        options(nostack, nomem)
    );

    (nr, [arg0, arg1, arg2, arg3, arg4, arg5])
}

/// 写入系统调用返回值
///
/// # Safety
/// 必须在异常上下文中调用
#[inline]
unsafe fn write_syscall_return(value: usize) {
    core::arch::asm!(
        "mov x0, {value}",
        value = in(reg) value,
        options(nostack, nomem)
    );
}

/// 用户态系统调用入口
///
/// 用户程序通过 `svc #0` 指令触发系统调用
/// 系统调用号放在 x8，参数放在 x0-x5，返回值在 x0
#[inline]
pub fn syscall(nr: usize, arg0: usize, arg1: usize, arg2: usize, arg3: usize, arg4: usize, arg5: usize) -> isize {
    let ret: isize;
    unsafe {
        core::arch::asm!(
            "mov x8, {nr}",
            "mov x0, {arg0}",
            "mov x1, {arg1}",
            "mov x2, {arg2}",
            "mov x3, {arg3}",
            "mov x4, {arg4}",
            "mov x5, {arg5}",
            "svc #0",
            "mov {ret}, x0",
            nr = in(reg) nr,
            arg0 = in(reg) arg0,
            arg1 = in(reg) arg1,
            arg2 = in(reg) arg2,
            arg3 = in(reg) arg3,
            arg4 = in(reg) arg4,
            arg5 = in(reg) arg5,
            ret = lateout(reg) ret,
            options(nostack, nomem)
        );
    }
    ret
}

/// 常用系统调用号定义
///
/// 遵循 Linux AArch64 系统调用约定
pub mod nr {
    /// io_setup - 初始化异步 I/O
    pub const IO_SETUP: usize = 0;
    /// io_destroy - 销毁异步 I/O 上下文
    pub const IO_DESTROY: usize = 1;
    /// io_submit - 提交异步 I/O 请求
    pub const IO_SUBMIT: usize = 2;
    /// io_cancel - 取消异步 I/O 请求
    pub const IO_CANCEL: usize = 3;
    /// io_getevents - 获取完成的异步 I/O 事件
    pub const IO_GETEVENTS: usize = 4;

    /// write - 写入数据到文件描述符
    pub const WRITE: usize = 64;
    /// read - 从文件描述符读取数据
    pub const READ: usize = 63;

    /// exit - 终止当前进程
    pub const EXIT: usize = 93;

    /// arch_specific_syscall - 架构特定系统调用起始号
    pub const ARCH_SPECIFIC: usize = 244;

    /// Harmonic OS 系统调用号
    pub mod harmonic {
        use super::ARCH_SPECIFIC;

        /// 测试系统调用
        pub const TEST: usize = ARCH_SPECIFIC + 0;
        /// 内存分配
        pub const MALLOC: usize = ARCH_SPECIFIC + 1;
        /// 内存释放
        pub const FREE: usize = ARCH_SPECIFIC + 2;
        /// 创建进程
        pub const SPAWN: usize = ARCH_SPECIFIC + 3;
        /// IPC 发送
        pub const IPC_SEND: usize = ARCH_SPECIFIC + 4;
        /// IPC 接收
        pub const IPC_RECV: usize = ARCH_SPECIFIC + 5;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_syscall_numbers() {
        assert_eq!(nr::WRITE, 64);
        assert_eq!(nr::READ, 63);
        assert_eq!(nr::EXIT, 93);
        assert_eq!(nr::harmonic::TEST, 244);
    }
}
