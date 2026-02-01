//! Harmonic 设备驱动模块
//!
//! 提供设备驱动框架和驱动程序

#![no_std]
#![warn(missing_docs)]

extern crate alloc;

use alloc::{sync::Arc, vec::Vec};

/// 设备驱动初始化
pub fn init() {
    // TODO: 初始化设备驱动
    // - 扫描 PCI 设备
    // - 加载对应的驱动程序
    // - 初始化核心驱动（键盘、鼠标、磁盘等）
}

/// 设备 ID
pub type DeviceId = u64;

/// 驱动 ID
pub type DriverId = u64;

/// 驱动接口
pub trait Driver: Send + Sync {
    /// 获取驱动名称
    fn name(&self) -> &str;

    /// 探测设备
    fn probe(&self, device: &DeviceInfo) -> Result<Arc<dyn Device>, DriverError>;

    /// 获取支持的设备 ID 列表
    fn supported_ids(&self) -> Vec<DeviceId>;
}

/// 设备接口
pub trait Device: Send + Sync {
    /// 读取设备
    fn read(&self, offset: u64, buf: &mut [u8]) -> Result<usize, DeviceError>;

    /// 写入设备
    fn write(&self, offset: u64, buf: &[u8]) -> Result<usize, DeviceError>;

    /// IO 控制
    fn ioctl(&self, cmd: u32, arg: usize) -> Result<usize, DeviceError>;
}

/// 设备信息
pub struct DeviceInfo;

/// 设备错误
pub enum DeviceError {
    NotFound,
    Busy,
    InvalidParam,
}

/// 驱动错误
pub enum DriverError {
    NotFound,
    NotSupported,
}

/// 设备管理器
pub struct DeviceManager;

pub mod pci {
    //! PCI 设备驱动
}

pub mod block {
    //! 块设备驱动
}

pub mod char {
    //! 字符设备驱动
}

pub mod net {
    //! 网络设备驱动
}
