//! Harmonic 进程管理模块
//!
//! 提供进程、线程、调度器、ELF加载等功能

#![no_std]
#![warn(missing_docs)]

pub mod ipc;
pub mod process;

/// 进程管理初始化
pub fn init() {
    // TODO: 初始化进程管理器
    // - 创建 init 进程
    // - 初始化调度器
    // - 设置系统调用处理
}

// 导出 ELF 加载相关类型
pub use process::{
    Process, Elf64Ehdr, Elf64Phdr,
};

// 导出 IPC 相关类型
pub use ipc::{
    Endpoint, EndpointManager, Message, MessageHeader, MessageType, MessageQueue,
    create_endpoint, destroy_endpoint, connect_endpoints,
    send_message, receive_message, send_receive_sync, reply_message,
    ipc_init,
};

/// 进程 ID
pub type ProcessId = u64;

/// 进程状态
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    /// 就绪态
    Ready,
    /// 运行态
    Running,
    /// 阻塞态
    Blocked,
    /// 已终止
    Terminated,
}

pub mod scheduler {
    //! 调度器实现
}

pub mod thread {
    //! 线程管理
}

pub mod sync {
    //! 进程同步原语（信号量、互斥锁等）
}
