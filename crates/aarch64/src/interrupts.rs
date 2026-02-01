//! AArch64 中断处理
//!
//! 提供异常向量表和中断处理基础设施

/// 启用中断
#[inline]
pub fn enable() {
    unsafe {
        core::arch::asm!("msr daifclr, #2", options(nostack));
    }
}

/// 禁用中断
#[inline]
pub fn disable() {
    unsafe {
        core::arch::asm!("msr daifset, #2", options(nostack));
    }
}

/// 异常类型
#[derive(Debug, Clone, Copy)]
pub enum ExceptionType {
    /// 同步异常（如指令中止、数据中止）
    Synchronous,
    /// IRQ（中断请求）
    Irq,
    /// FIQ（快速中断请求）
    Fiq,
    /// SError（系统错误）
    SError,
}

/// 异常来源
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExceptionSource {
    /// 从当前EL
    CurrentEL,
    /// 从较低EL，使用AArch64
    LowerELAArch64,
    /// 从较低EL，使用AArch32
    LowerELAArch32,
}

/// 同步异常原因
#[derive(Debug, Clone, Copy)]
pub enum SyncExceptionReason {
    Unknown,
    InstructionAbort { esr: u64 },
    DataAbort { esr: u64 },
    PCAlignment { esr: u64 },
    SPAlignment { esr: u64 },
    Trap { esr: u64 },
    Breakpoint { esr: u64 },
    Other { esr: u64 },
}

/// 中断处理器trait
pub trait InterruptHandler {
    /// 处理中断
    fn handle(&self, irq: u32);
}

/// 异常处理器trait
pub trait ExceptionHandler {
    /// 处理异常
    fn handle_exception(&self, exc_type: ExceptionType, source: ExceptionSource, esr: u64, far: u64);
}

// 全局异常处理器（简化版，后续可以改进为注册表）
static mut EXCEPTION_HANDLER: Option<&'static dyn ExceptionHandler> = None;

/// 注册异常处理器
pub fn register_exception_handler(handler: &'static dyn ExceptionHandler) {
    unsafe {
        let handler_ptr = core::ptr::addr_of_mut!(EXCEPTION_HANDLER);
        *handler_ptr = Some(handler);
    }
}

// 中断处理器注册表（最大支持 1020 个中断）
static mut IRQ_HANDLERS: [Option<&'static dyn InterruptHandler>; 1020] = [None; 1020];

/// 注册中断处理器
///
/// # 参数
/// - `irq`: 中断号
/// - `handler`: 中断处理器
pub fn register_irq_handler(irq: u32, handler: &'static dyn InterruptHandler) {
    if irq < 1020 {
        unsafe {
            let handlers_ptr = core::ptr::addr_of_mut!(IRQ_HANDLERS);
            (*handlers_ptr)[irq as usize] = Some(handler);
        }
    }
}

/// 处理 IRQ 异常
fn handle_irq() {
    unsafe {
        // 获取 GIC 实例
        if let Some(gic_ptr) = crate::gic::get_gic() {
            // 确认中断，获取中断号
            let irq_ack = (*gic_ptr).acknowledge_irq();
            let irq = irq_ack & 0x3FF; // 提取中断号

            // 检查是否是 spurious interrupt (1023)
            if irq != 1023 {
                // 调用注册的处理器（使用原始指针访问）
                let handlers_ptr = core::ptr::addr_of!(IRQ_HANDLERS);
                if let Some(handler) = (*handlers_ptr).get(irq as usize) {
                    if let Some(h) = handler {
                        h.handle(irq);
                    }
                }

                // 完成中断处理
                (*gic_ptr).end_of_interrupt(irq);
            }
        }
    }
}

/// 异常向量表处理函数（通过汇编调用）
// 注意：这些函数声明用于类型检查，实际定义在汇编中
unsafe extern "C" {
    /// 同步异常 - 当前EL - SP0
    fn sync_sp0_el0();
    /// IRQ异常 - 当前EL - SP0
    fn irq_sp0_el0();
    /// FIQ异常 - 当前EL - SP0
    fn fiq_sp0_el0();
    /// SError异常 - 当前EL - SP0
    fn serror_sp0_el0();
    /// 同步异常 - 当前EL - SPx
    fn sync_spx_el1();
    /// IRQ异常 - 当前EL - SPx
    fn irq_spx_el1();
    /// FIQ异常 - 当前EL - SPx
    fn fiq_spx_el1();
    /// SError异常 - 当前EL - SPx
    fn serror_spx_el1();
    /// 同步异常 - 较低EL (AArch64)
    fn sync_lower_aarch64();
    /// IRQ异常 - 较低EL (AArch64)
    fn irq_lower_aarch64();
    /// FIQ异常 - 较低EL (AArch64)
    fn fiq_lower_aarch64();
    /// SError异常 - 较低EL (AArch64)
    fn serror_lower_aarch64();
    /// 同步异常 - 较低EL (AArch32)
    fn sync_lower_aarch32();
    /// IRQ异常 - 较低EL (AArch32)
    fn irq_lower_aarch32();
    /// FIQ异常 - 较低EL (AArch32)
    fn fiq_lower_aarch32();
    /// SError异常 - 较低EL (AArch32)
    fn serror_lower_aarch32();
}

/// 读取ESR_EL1（异常综合寄存器）
#[inline]
fn read_esr_el1() -> u64 {
    let esr: u64;
    unsafe {
        core::arch::asm!("mrs {esr}, esr_el1", esr = out(reg) esr, options(nostack, nomem));
    }
    esr
}

/// 读取FAR_EL1（故障地址寄存器）
#[inline]
fn read_far_el1() -> u64 {
    let far: u64;
    unsafe {
        core::arch::asm!("mrs {far}, far_el1", far = out(reg) far, options(nostack, nomem));
    }
    far
}

/// 默认异常处理器实现
struct DefaultExceptionHandler;

impl ExceptionHandler for DefaultExceptionHandler {
    fn handle_exception(&self, exc_type: ExceptionType, _source: ExceptionSource, _esr: u64, _far: u64) {
        use crate::println;

        // 打印异常信息
        println("");
        println("╔════════════════════════════════════════════════════════════════╗");
        println("║                    EXCEPTION OCCURRED                             ║");
        println("╠════════════════════════════════════════════════════════════════╣");

        // 打印异常类型
        match exc_type {
            ExceptionType::Synchronous => println("║ Type: Synchronous"),
            ExceptionType::Irq => println("║ Type: IRQ"),
            ExceptionType::Fiq => println("║ Type: FIQ"),
            ExceptionType::SError => println("║ Type: SError"),
        }

        println("║ Exception occurred in kernel mode");
        println("║ System halted");
        println("╚════════════════════════════════════════════════════════════════╝");

        // 停止系统
        loop {
            crate::halt();
        }
    }
}

/// 异常分发器
fn dispatch_exception(exc_type: ExceptionType, source: ExceptionSource) {
    match exc_type {
        ExceptionType::Irq => {
            // IRQ 特殊处理 - 使用 GIC
            handle_irq();
        }
        ExceptionType::Synchronous => {
            // 读取 ESR_EL1 来判断异常类型
            let esr = read_esr_el1();
            let far = read_far_el1();

            // ESR_EL1 的 EC 字段 (位 [31:26]) 表示异常类别
            let ec = (esr >> 26) & 0x3F;

            // EC == 0x15 表示 SVC 指令执行 (系统调用)
            if ec == 0x15 && source != ExceptionSource::CurrentEL {
                // 这是来自用户态的系统调用
                unsafe {
                    harmonic_syscall::handle_syscall_exception(esr, far);
                }
            } else {
                // 其他同步异常使用通用处理器
                unsafe {
                    let handler_ptr = core::ptr::addr_of!(EXCEPTION_HANDLER);
                    if let Some(handler) = *handler_ptr {
                        handler.handle_exception(exc_type, source, esr, far);
                    } else {
                        // 使用默认处理器
                        let default_handler = DefaultExceptionHandler;
                        default_handler.handle_exception(exc_type, source, esr, far);
                    }
                }
            }
        }
        _ => {
            // 其他异常类型
            let esr = read_esr_el1();
            let far = read_far_el1();

            unsafe {
                let handler_ptr = core::ptr::addr_of!(EXCEPTION_HANDLER);
                if let Some(handler) = *handler_ptr {
                    handler.handle_exception(exc_type, source, esr, far);
                } else {
                    // 使用默认处理器
                    let default_handler = DefaultExceptionHandler;
                    default_handler.handle_exception(exc_type, source, esr, far);
                }
            }
        }
    }
}

// 导出异常处理函数，供汇编调用

// 导出异常处理函数，供汇编调用
#[unsafe(export_name = "exception_handler_sync_sp0_el0")]
pub extern "C" fn exception_handler_sync_sp0_el0() {
    dispatch_exception(ExceptionType::Synchronous, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_irq_sp0_el0")]
pub extern "C" fn exception_handler_irq_sp0_el0() {
    dispatch_exception(ExceptionType::Irq, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_fiq_sp0_el0")]
pub extern "C" fn exception_handler_fiq_sp0_el0() {
    dispatch_exception(ExceptionType::Fiq, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_serror_sp0_el0")]
pub extern "C" fn exception_handler_serror_sp0_el0() {
    dispatch_exception(ExceptionType::SError, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_sync_spx_el1")]
pub extern "C" fn exception_handler_sync_spx_el1() {
    dispatch_exception(ExceptionType::Synchronous, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_irq_spx_el1")]
pub extern "C" fn exception_handler_irq_spx_el1() {
    dispatch_exception(ExceptionType::Irq, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_fiq_spx_el1")]
pub extern "C" fn exception_handler_fiq_spx_el1() {
    dispatch_exception(ExceptionType::Fiq, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_serror_spx_el1")]
pub extern "C" fn exception_handler_serror_spx_el1() {
    dispatch_exception(ExceptionType::SError, ExceptionSource::CurrentEL);
}

#[unsafe(export_name = "exception_handler_sync_lower_aarch64")]
pub extern "C" fn exception_handler_sync_lower_aarch64() {
    dispatch_exception(ExceptionType::Synchronous, ExceptionSource::LowerELAArch64);
}

#[unsafe(export_name = "exception_handler_irq_lower_aarch64")]
pub extern "C" fn exception_handler_irq_lower_aarch64() {
    dispatch_exception(ExceptionType::Irq, ExceptionSource::LowerELAArch64);
}

#[unsafe(export_name = "exception_handler_fiq_lower_aarch64")]
pub extern "C" fn exception_handler_fiq_lower_aarch64() {
    dispatch_exception(ExceptionType::Fiq, ExceptionSource::LowerELAArch64);
}

#[unsafe(export_name = "exception_handler_serror_lower_aarch64")]
pub extern "C" fn exception_handler_serror_lower_aarch64() {
    dispatch_exception(ExceptionType::SError, ExceptionSource::LowerELAArch64);
}

#[unsafe(export_name = "exception_handler_sync_lower_aarch32")]
pub extern "C" fn exception_handler_sync_lower_aarch32() {
    dispatch_exception(ExceptionType::Synchronous, ExceptionSource::LowerELAArch32);
}

#[unsafe(export_name = "exception_handler_irq_lower_aarch32")]
pub extern "C" fn exception_handler_irq_lower_aarch32() {
    dispatch_exception(ExceptionType::Irq, ExceptionSource::LowerELAArch32);
}

#[unsafe(export_name = "exception_handler_fiq_lower_aarch32")]
pub extern "C" fn exception_handler_fiq_lower_aarch32() {
    dispatch_exception(ExceptionType::Fiq, ExceptionSource::LowerELAArch32);
}

#[unsafe(export_name = "exception_handler_serror_lower_aarch32")]
pub extern "C" fn exception_handler_serror_lower_aarch32() {
    dispatch_exception(ExceptionType::SError, ExceptionSource::LowerELAArch32);
}
