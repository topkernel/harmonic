//! Harmonic 系统调用模块
//!
//! 提供系统调用处理和 ABI 兼容层

#![no_std]
#![warn(missing_docs)]

pub mod syscall;

// 导出系统调用相关类型
pub use syscall::{
    SyscallHandler,
    SYSCALL_NR, SYSCALL_RET,
    SYSCALL_ARG0, SYSCALL_ARG1, SYSCALL_ARG2, SYSCALL_ARG3,
    SYSCALL_ARG4, SYSCALL_ARG5, SYSCALL_ARG6,
    handle_syscall_exception, register_syscall_handler, syscall,
    nr,
};

/// 系统调用结果
pub type SyscallResult = Result<i64, SyscallError>;

/// 系统调用错误
#[derive(Clone, Copy)]
pub enum SyscallError {
    /// 操作不允许
    EPERM,
    /// 文件不存在
    ENOENT,
    /// 函数未实现
    ENOSYS,
}

/// Linux ABI 兼容层
#[cfg(feature = "linux_compat")]
pub struct LinuxSyscallHandler;

#[cfg(feature = "linux_compat")]
impl SyscallHandler for LinuxSyscallHandler {
    fn handle_syscall(&self, nr: usize, args: &[usize; 6]) -> isize {
        // TODO: 将 Linux 系统调用映射到原生调用
        // 参考：https://man7.org/linux/man-pages/man2/syscalls.2.html
        match nr {
            1 => self.sys_write(args),
            0 => self.sys_read(args),
            _ => -1, // ENOSYS
        }
    }
}

#[cfg(feature = "linux_compat")]
impl LinuxSyscallHandler {
    fn sys_write(&self, _args: &[usize; 6]) -> isize {
        // TODO: 实现 write 系统调用
        0
    }

    fn sys_read(&self, _args: &[usize; 6]) -> isize {
        // TODO: 实现 read 系统调用
        0
    }
}

pub mod native {
    //! 原生系统调用接口
}

pub mod linux {
    //! Linux ABI 兼容层
    #[cfg(feature = "linux_compat")]
    pub use super::LinuxSyscallHandler;
}
