//! Harmonic 内存管理模块
//!
//! 提供物理内存分配、虚拟内存管理、堆内存分配等功能

#![no_std]
#![warn(missing_docs)]

pub mod allocator;

/// 内存管理初始化
pub fn init() {
    // TODO: 初始化内存管理器
    // - 检测可用物理内存
    // - 初始化物理内存分配器
    // - 设置内核页表
    // - 初始化堆分配器
}

// 导出内存分配器常用类型
pub use allocator::{
    PhysFrame, BitmapFrameAllocator,
    FRAME_SIZE,
};
