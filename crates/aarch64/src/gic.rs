//! AArch64 通用中断控制器 (GIC) 驱动
//!
//! 支持 GICv3，用于 QEMU virt 平台
//!
//! ## GIC 架构
//!
//! GIC 由以下组件组成：
//! - **Distributor (GICD)**：管理所有中断源，控制中断路由和优先级
//! - **Redistributor (GICR)**：每个 CPU 一个，管理 PPI 和 SGI
//! - **CPU Interface**：CPU 接口，用于中断确认和完成

/// QEMU virt 平台 GICv3 基地址
#[cfg(feature = "qemu-virt")]
const GICD_BASE: usize = 0x0800_0000;
#[cfg(feature = "qemu-virt")]
const GICR_BASE: usize = 0x080A_0000;

/// GIC Distributor 寄存器偏移
mod gicd_offsets {
    pub const CTLR: usize = 0x0000;     // Distributor Control Register
    pub const TYPER: usize = 0x0004;    // Interrupt Controller Type Register
    pub const ISENABLER: usize = 0x0100; // Interrupt Set-Enable Registers
    pub const ICENABLER: usize = 0x0180; // Interrupt Clear-Enable Registers
}

/// GIC Redistributor 寄存器偏移
mod gicr_offsets {
    pub const CTLR: usize = 0x0000;     // Redistributor Control Register
}

/// 中断类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum InterruptType {
    /// SGI (Software Generated Interrupt) - ID 0-15
    Sgi = 0,
    /// PPI (Private Peripheral Interrupt) - ID 16-31
    Ppi = 1,
    /// SPI (Shared Peripheral Interrupt) - ID 32-1019
    Spi = 2,
}

/// 中断触发方式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterruptTrigger {
    /// 电平触发 (Level-sensitive)
    Level,
    /// 边沿触发 (Edge-triggered)
    Edge,
}

/// GIC 驱动结构
pub struct Gic {
    gicd_base: usize,
    gicr_base: usize,
    max_irqs: u32,
}

impl Gic {
    /// 创建新的 GIC 实例
    #[cfg(feature = "qemu-virt")]
    pub const fn new() -> Self {
        Self {
            gicd_base: GICD_BASE,
            gicr_base: GICR_BASE,
            max_irqs: 256, // 简化：固定为 256 个中断
        }
    }

    /// 初始化 GIC（最简化版本）
    pub unsafe fn init(&mut self) {
        // 最简单的初始化：只启用 Distributor
        // 不进行复杂的配置，避免 QEMU 兼容性问题
        self.write_gicd(gicd_offsets::CTLR, 0b11); // 启用 Group 0 和 Group 1
    }

    /// 启用中断
    ///
    /// # 参数
    /// - `irq`: 中断号 (0-1019)
    pub unsafe fn enable_irq(&self, irq: u32) {
        if irq < 32 {
            // SGI 或 PPI - 使用 Redistributor
            let offset = gicr_offsets::CTLR;
            // 简化：只启用 Distributor 的中断
        } else {
            // SPI - 使用 Distributor
            let offset = gicd_offsets::ISENABLER + ((irq / 32) * 4) as usize;
            self.write_gicd(offset, 1 << (irq % 32));
        }
    }

    /// 禁用中断
    ///
    /// # 参数
    /// - `irq`: 中断号 (0-1019)
    pub unsafe fn disable_irq(&self, irq: u32) {
        if irq >= 32 {
            let offset = gicd_offsets::ICENABLER + ((irq / 32) * 4) as usize;
            self.write_gicd(offset, 1 << (irq % 32));
        }
    }

    /// 设置中断优先级
    ///
    /// # 参数
    /// - `irq`: 中断号
    /// - `priority`: 优先级 (0-255，数值越小优先级越高)
    pub unsafe fn set_priority(&self, _irq: u32, _priority: u8) {
        // 简化：暂不实现
    }

    /// 确认中断 (Interrupt Acknowledge)
    ///
    /// 返回最高优先级的挂起中断号
    pub unsafe fn acknowledge_irq(&self) -> u32 {
        // 简化：读取 IAR1 (Group 1)
        // 偏移 0xC0 是 Group 1 的 IAR
        let iar = self.read_gicr(0xC0);
        iar & 0x3FF // 提取中断号
    }

    /// 完成中断处理 (End of Interrupt)
    ///
    /// # 参数
    /// - `irq`: 要完成的中断号
    pub unsafe fn end_of_interrupt(&self, irq: u32) {
        // 写入 EOIR1 (Group 1)
        self.write_gicr(0xC0, irq as u32);
    }

    /// 发送 SGI (Software Generated Interrupt)
    ///
    /// # 参数
    /// - `sgi`: SGI 编号 (0-15)
    /// - `target`: 目标 CPU 掩码 (位 0-7)
    pub unsafe fn send_sgi(&self, _sgi: u32, _target: u8) {
        // 简化：暂不实现
    }

    /// 获取中断类型
    pub fn get_irq_type(&self, irq: u32) -> InterruptType {
        match irq {
            0..=15 => InterruptType::Sgi,
            16..=31 => InterruptType::Ppi,
            _ => InterruptType::Spi,
        }
    }

    /// 读取 GICD 寄存器
    #[inline]
    unsafe fn read_gicd(&self, offset: usize) -> u32 {
        ((self.gicd_base + offset) as *const u32).read_volatile()
    }

    /// 写入 GICD 寄存器
    #[inline]
    unsafe fn write_gicd(&self, offset: usize, value: u32) {
        ((self.gicd_base + offset) as *mut u32).write_volatile(value);
    }

    /// 读取 GICR 寄存器
    #[inline]
    unsafe fn read_gicr(&self, offset: usize) -> u32 {
        ((self.gicr_base + offset) as *const u32).read_volatile()
    }

    /// 写入 GICR 寄存器
    #[inline]
    unsafe fn write_gicr(&self, offset: usize, value: u32) {
        ((self.gicr_base + offset) as *mut u32).write_volatile(value);
    }
}

/// 全局 GIC 实例（使用原始指针）
static mut GIC_STORAGE: [u8; core::mem::size_of::<Gic>()] = [0; core::mem::size_of::<Gic>()];
static mut GIC_INITIALIZED: bool = false;

/// 初始化 GIC 子系统
pub unsafe fn init() {
    let gic = Gic::new();
    // 使用 ptr::write 避免创建引用
    let gic_ptr = core::ptr::addr_of_mut!(GIC_STORAGE) as *mut Gic;
    core::ptr::write(gic_ptr, gic);

    // 设置初始化标志
    let init_ptr = core::ptr::addr_of_mut!(GIC_INITIALIZED);
    *init_ptr = true;

    // 调用 init
    (*gic_ptr).init();
}

/// 获取 GIC 实例的指针
///
/// # Safety
/// 必须在 GIC 初始化后调用
pub unsafe fn get_gic() -> Option<*const Gic> {
    let init_ptr = core::ptr::addr_of!(GIC_INITIALIZED);
    if *init_ptr {
        let gic_ptr = core::ptr::addr_of!(GIC_STORAGE) as *const Gic;
        Some(gic_ptr)
    } else {
        None
    }
}

/// QEMU virt 平台常用中断号
#[cfg(feature = "qemu-virt")]
pub mod irq {
    /// UART0 中断 (QEMU virt)
    pub const UART0: u32 = 1;

    /// UART1 中断 (可选)
    pub const UART1: u32 = 33 + 1;

    /// Timer 中断
    pub const TIMER: u32 = 30;
}
