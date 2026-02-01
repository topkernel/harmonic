//! Harmonic 网络协议栈模块
//!
//! 提供 TCP/IP 协议栈实现

#![no_std]
#![warn(missing_docs)]

/// 网络协议栈初始化
pub fn init() {
    // TODO: 初始化网络协议栈
    // - 注册网络设备驱动
    // - 初始化各层协议
    // - 启动网络处理线程
}

/// TCP/IP 协议栈
pub struct TcpIpStack {
    _ethernet: EthernetLayer,
    _ip: IpLayer,
    _tcp: TcpLayer,
    _udp: UdpLayer,
}

impl TcpIpStack {
    pub const fn new() -> Self {
        Self {
            _ethernet: EthernetLayer::new(),
            _ip: IpLayer::new(),
            _tcp: TcpLayer::new(),
            _udp: UdpLayer::new(),
        }
    }

    pub fn handle_packet(&self, _packet: &[u8]) -> Result<(), NetworkError> {
        // TODO: 实现协议栈处理流水线
        Ok(())
    }
}

/// 网络错误
pub enum NetworkError {
    InvalidPacket,
    UnsupportedProtocol,
}

/// TCP 层
pub struct TcpLayer;

impl TcpLayer {
    pub const fn new() -> Self {
        Self
    }
}

/// UDP 层
pub struct UdpLayer;

impl UdpLayer {
    pub const fn new() -> Self {
        Self
    }
}

/// IP 层
pub struct IpLayer;

impl IpLayer {
    pub const fn new() -> Self {
        Self
    }
}

/// 以太网层
pub struct EthernetLayer;

impl EthernetLayer {
    pub const fn new() -> Self {
        Self
    }
}

pub mod tcp {
    //! TCP 协议实现
}

pub mod udp {
    //! UDP 协议实现
}

pub mod ip {
    //! IP 协议实现
}

pub mod ethernet {
    //! 以太网协议实现
}
