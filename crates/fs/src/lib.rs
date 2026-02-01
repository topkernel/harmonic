//! Harmonic 文件系统模块
//!
//! 提供虚拟文件系统和具体文件系统实现

#![no_std]
#![warn(missing_docs)]

extern crate alloc;

use alloc::boxed::Box;

/// 文件系统初始化
pub fn init() {
    // TODO: 初始化文件系统
    // - 注册根文件系统
    // - 挂载必要的文件系统
    // - 初始化 VFS 层
}

/// 虚拟文件系统接口
pub trait FileSystem: Send + Sync {
    /// 挂载文件系统
    fn mount(&self, mountpoint: &Path) -> Result<(), FsError>;

    /// 打开文件
    fn open(&self, path: &Path, flags: OpenFlags) -> Result<Box<dyn File>, FsError>;
}

/// 文件接口
pub trait File: Send + Sync {
    /// 读取文件
    fn read(&self, buf: &mut [u8]) -> Result<usize, IoError>;

    /// 写入文件
    fn write(&self, buf: &[u8]) -> Result<usize, IoError>;

    /// 定位文件位置
    fn seek(&self, offset: SeekFrom) -> Result<u64, IoError>;
}

/// 文件系统错误
pub enum FsError {
    NotFound,
    PermissionDenied,
    InvalidInput,
}

/// IO 错误
pub enum IoError {
    InvalidInput,
}

/// 打开标志
pub struct OpenFlags;

/// 路径类型
pub struct Path;

/// 查找位置
pub enum SeekFrom {
    Start(u64),
    End(i64),
    Current(i64),
}

/// 挂载管理器
pub struct MountManager;

pub mod vfs {
    //! 虚拟文件系统
}

pub mod ext4 {
    //! ext4 兼容文件系统实现
}

pub mod fat {
    //! FAT 文件系统实现
}

pub mod devfs {
    //! 设备文件系统
}

pub mod pipe {
    //! 管道文件系统
}
