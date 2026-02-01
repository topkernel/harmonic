//! 物理内存分配器
//!
//! 使用位图（bitmap）算法实现物理页帧分配器
//! - 每个 bit 代表一个 4KB 物理页
//! - 1 = 已使用，0 = 空闲

use core::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// 物理页大小（4KB）
pub const FRAME_SIZE: usize = 4096;

/// 物理帧类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysFrame(usize);

impl PhysFrame {
    /// 从物理地址创建帧
    pub const fn containing_address(addr: usize) -> Self {
        Self(addr / FRAME_SIZE)
    }

    /// 获取帧的起始物理地址
    pub const fn start_address(self) -> usize {
        self.0 * FRAME_SIZE
    }

    /// 获取帧编号
    pub const fn number(self) -> usize {
        self.0
    }

    /// 下一个帧
    pub const fn next(self) -> Self {
        Self(self.0 + 1)
    }
}

/// 位图物理帧分配器
pub struct BitmapFrameAllocator {
    /// 位图基地址
    bitmap_base: usize,

    /// 位图大小（字节数）
    bitmap_size: usize,

    /// 可用内存起始地址
    memory_start: usize,

    /// 可用内存大小
    memory_size: usize,

    /// 总帧数
    total_frames: usize,

    /// 已分配帧数
    allocated_frames: AtomicUsize,

    /// 是否已初始化
    initialized: AtomicBool,
}

impl BitmapFrameAllocator {
    /// 创建新的帧分配器（未初始化）
    pub const fn new() -> Self {
        Self {
            bitmap_base: 0,
            bitmap_size: 0,
            memory_start: 0,
            memory_size: 0,
            total_frames: 0,
            allocated_frames: AtomicUsize::new(0),
            initialized: AtomicBool::new(false),
        }
    }

    /// 初始化帧分配器
    ///
    /// # 参数
    /// - `bitmap_base`: 位图内存基地址
    /// - `bitmap_size`: 位图大小（字节数）
    /// - `memory_start`: 可用物理内存起始地址
    /// - `memory_size`: 可用物理内存大小
    ///
    /// # Safety
    /// - `bitmap_base` 必须指向有效的可写内存
    /// - 位图大小必须足够大以容纳所有帧
    pub unsafe fn init(&mut self, bitmap_base: usize, bitmap_size: usize, memory_start: usize, memory_size: usize) {
        self.bitmap_base = bitmap_base;
        self.bitmap_size = bitmap_size;
        self.memory_start = memory_start;
        self.memory_size = memory_size;

        // 计算总帧数
        self.total_frames = memory_size / FRAME_SIZE;

        // 清空位图（全部标记为空闲）
        let bitmap = unsafe {
            core::slice::from_raw_parts_mut(bitmap_base as *mut u64, bitmap_size / 8)
        };
        for word in bitmap.iter_mut() {
            *word = 0;
        }

        // 标记位图占用的帧为已使用
        let bitmap_frames = (bitmap_size + FRAME_SIZE - 1) / FRAME_SIZE;
        let bitmap_start_frame = PhysFrame::containing_address(memory_start);
        for i in 0..bitmap_frames {
            self.set_frame_used(bitmap_start_frame.number() + i);
        }

        // 标记内核代码占用的帧为已使用
        // TODO: 从设备树或启动信息获取准确的内核大小
        // 这里暂时假设内核占用前 16MB
        let kernel_frames = 16 * 1024 * 1024 / FRAME_SIZE;
        let kernel_start_frame = PhysFrame::containing_address(0x4000_0000);
        for i in 0..kernel_frames {
            if kernel_start_frame.number() + i < self.total_frames {
                self.set_frame_used(kernel_start_frame.number() + i);
            }
        }

        self.initialized.store(true, Ordering::Release);
    }

    /// 分配一个物理帧
    ///
    /// 返回 `Some(PhysFrame)` 如果成功，`None` 如果内存不足
    pub fn allocate_frame(&self) -> Option<PhysFrame> {
        if !self.initialized.load(Ordering::Acquire) {
            panic!("Frame allocator not initialized!");
        }

        // 在位图中查找第一个空闲帧
        for frame_idx in 0..self.total_frames {
            if !self.is_frame_used(frame_idx) {
                // 标记为已使用
                self.set_frame_used(frame_idx);
                self.allocated_frames.fetch_add(1, Ordering::Relaxed);
                return Some(PhysFrame(frame_idx));
            }
        }

        None // 内存不足
    }

    /// 释放一个物理帧
    ///
    /// # Safety
    /// - 必须确保该帧是通过 `allocate_frame` 分配的
    /// - 必须确保没有其他引用指向该帧
    pub unsafe fn deallocate_frame(&self, frame: PhysFrame) {
        if !self.initialized.load(Ordering::Acquire) {
            panic!("Frame allocator not initialized!");
        }

        let frame_idx = frame.number();

        if frame_idx >= self.total_frames {
            panic!("Invalid frame number: {}", frame_idx);
        }

        if !self.is_frame_used(frame_idx) {
            panic!("Double free of frame: {}", frame_idx);
        }

        // 标记为空闲
        self.set_frame_free(frame_idx);
        self.allocated_frames.fetch_sub(1, Ordering::Relaxed);
    }

    /// 检查帧是否已使用
    fn is_frame_used(&self, frame_idx: usize) -> bool {
        let word_idx = frame_idx / 64;
        let bit_idx = frame_idx % 64;

        unsafe {
            let bitmap = core::slice::from_raw_parts(self.bitmap_base as *const u64, self.bitmap_size / 8);
            (bitmap[word_idx] >> bit_idx) & 1 == 1
        }
    }

    /// 标记帧为已使用
    fn set_frame_used(&self, frame_idx: usize) {
        let word_idx = frame_idx / 64;
        let bit_idx = frame_idx % 64;

        unsafe {
            let bitmap = core::slice::from_raw_parts_mut(self.bitmap_base as *mut u64, self.bitmap_size / 8);
            bitmap[word_idx] |= 1 << bit_idx;
        }
    }

    /// 标记帧为空闲
    fn set_frame_free(&self, frame_idx: usize) {
        let word_idx = frame_idx / 64;
        let bit_idx = frame_idx % 64;

        unsafe {
            let bitmap = core::slice::from_raw_parts_mut(self.bitmap_base as *mut u64, self.bitmap_size / 8);
            bitmap[word_idx] &= !(1 << bit_idx);
        }
    }

    /// 获取总帧数
    pub fn total_frames(&self) -> usize {
        self.total_frames
    }

    /// 获取已分配帧数
    pub fn allocated_frames(&self) -> usize {
        self.allocated_frames.load(Ordering::Relaxed)
    }

    /// 获取空闲帧数
    pub fn free_frames(&self) -> usize {
        self.total_frames - self.allocated_frames.load(Ordering::Relaxed)
    }

    /// 获取使用率（百分比）
    pub fn usage_percent(&self) -> f64 {
        let allocated = self.allocated_frames.load(Ordering::Relaxed) as f64;
        let total = self.total_frames as f64;
        (allocated / total) * 100.0
    }
}

/// 全局物理帧分配器
static mut FRAME_ALLOCATOR: BitmapFrameAllocator = BitmapFrameAllocator::new();

/// 初始化全局物理帧分配器
///
/// # 参数
/// - `bitmap_base`: 位图内存基地址
/// - `bitmap_size`: 位图大小（字节数）
/// - `memory_start`: 可用物理内存起始地址
/// - `memory_size`: 可用物理内存大小
///
/// # Safety
/// - 只能调用一次
/// - 参数必须有效
pub unsafe fn init_frame_allocator(bitmap_base: usize, bitmap_size: usize, memory_start: usize, memory_size: usize) {
    unsafe {
        let alloc_ptr = core::ptr::addr_of_mut!(FRAME_ALLOCATOR);
        (*alloc_ptr).init(bitmap_base, bitmap_size, memory_start, memory_size);
    }
}

/// 分配一个物理帧
pub fn allocate_frame() -> Option<PhysFrame> {
    unsafe {
        let alloc_ptr = core::ptr::addr_of!(FRAME_ALLOCATOR);
        (*alloc_ptr).allocate_frame()
    }
}

/// 释放一个物理帧
///
/// # Safety
/// - 必须确保该帧是通过 `allocate_frame` 分配的
pub unsafe fn deallocate_frame(frame: PhysFrame) {
    unsafe {
        let alloc_ptr = core::ptr::addr_of_mut!(FRAME_ALLOCATOR);
        (*alloc_ptr).deallocate_frame(frame);
    }
}

/// 获取内存使用统计
pub fn frame_allocator_stats() -> (usize, usize, usize) {
    unsafe {
        let alloc_ptr = core::ptr::addr_of!(FRAME_ALLOCATOR);
        let total = (*alloc_ptr).total_frames();
        let allocated = (*alloc_ptr).allocated_frames();
        let free = (*alloc_ptr).free_frames();
        (total, allocated, free)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phys_frame() {
        let addr = 0x1000;
        let frame = PhysFrame::containing_address(addr);
        assert_eq!(frame.number(), 0);
        assert_eq!(frame.start_address(), 0);

        let addr2 = 0x5000;
        let frame2 = PhysFrame::containing_address(addr2);
        assert_eq!(frame2.number(), 1);
        assert_eq!(frame2.start_address(), 0x1000);
    }

    #[test]
    fn test_frame_size() {
        assert_eq!(FRAME_SIZE, 4096);
    }
}
