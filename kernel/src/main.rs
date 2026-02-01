//! Harmonic 内核
//!
//! ## 设计理念
//!
//! Harmonic OS 遵循**完全组件化 + 最小内核**的设计原则：
//! - 内核态只保留：中断处理、上下文切换、系统调用分发
//! - 其他组件（进程管理、内存管理、文件系统等）可编译为内核态或用户态
//!
//! ## 编译模式
//!
//! 根据编译时 features，可以选择不同的运行模式：
//!
//! ### 最小内核模式（默认）
//! - `default = ["aarch64", "syscall"]`
//! - 只包含架构抽象和系统调用接口
//! - 进程管理、内存管理等作为用户态服务运行
//! - 适用于服务器、需要高可靠性的场景
//!
//! ### 嵌入式模式
//! - `--features embedded`
//! - 包含所有核心模块在内核态
//! - 适用于资源受限、需要高性能的场景
//!
//! ### 完整模式（宏内核）
//! - `--features all`
//! - 所有模块编译到内核态
//! - 适用于追求极致性能的场景
//!
//! ## 模块说明
//!
//! - **mm**：内存管理（可内核态或用户态 MemD 服务）
//! - **process**：进程管理（可内核态或用户态 ProcD 服务）
//! - **driver**：设备驱动（可内核态或用户态 DrvMgrD 服务）
//! - **fs**：文件系统（通常为用户态 FSD 服务）
//! - **net**：网络协议栈（通常为用户态 NetD 服务）
//!
//! 详细设计请参考：[docs/design.md](../docs/design.md)

#![no_std]
#![no_main]
#![warn(missing_docs)]

// 架构选择：通过 features 选择架构 crate
#[cfg(feature = "aarch64")]
use harmonic_aarch64 as arch;

#[cfg(feature = "x86_64")]
use harmonic_x86_64 as arch;

#[cfg(feature = "riscv64")]
use harmonic_riscv64 as arch;

use arch::interrupts;

/// 显示启动 Logo（带动画效果）
fn print_logo() {
    use arch::println;

    // 清屏
    for _ in 0..4 {
        println("");
    }

    // 打印 Logo（逐行显示动画效果）
    println("┌────────────────────────────────────────────────────────────┐");
    println("│                                                            │");
    println("│                   H A R M O N I C                          │");
    println("│                                                            │");
    println("└────────────────────────────────────────────────────────────┘");
}

/// 占位全局内存分配器（仅用于最小内核模式）
///
/// ## 说明
///
/// 在最小内核模式（default features）下，不启用内存管理模块，
/// 因此无法进行堆分配。此占位分配器确保内核能编译通过。
///
/// ## 使用堆分配
///
/// 如果需要使用堆分配，请启用以下 feature 之一：
/// - `--features mm`：使用 harmonic-mm 提供的内核态堆分配器
/// - 用户态 MemD 服务：通过系统调用请求内存分配
///
/// ## 注意
///
/// 在未启用内存管理的配置下，任何堆分配操作都会导致 panic。
struct DummyAllocator;

unsafe impl core::alloc::GlobalAlloc for DummyAllocator {
    unsafe fn alloc(&self, _layout: core::alloc::Layout) -> *mut u8 {
        // 在最小内核模式下不支持堆分配
        core::ptr::null_mut()
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: core::alloc::Layout) {
        // 无操作
    }
}

#[global_allocator]
static ALLOCATOR: DummyAllocator = DummyAllocator;

/// 内核恐慌处理
#[cfg(not(test))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    interrupts::disable();
    loop {
        arch::halt();
    }
}

/// 内核入口点
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // 0. 显示启动 Logo
    print_logo();

    // 1. 早期架构初始化（设置异常向量表等）
    arch::init_early();

    // 2. 打印启动信息
    use arch::println;
    println("");
    println("[✓] Architecture initialization complete");
    println("[>] Current privilege level: EL1 (Kernel Mode)");

    // 3. 初始化中断控制器 (GIC)
    #[cfg(feature = "aarch64")]
    {
        use arch::gic;
        println("[>] Initializing GIC (Generic Interrupt Controller)...");
        unsafe {
            gic::init();
        }
        println("[✓] GIC initialized");
    }

    // 4. 内存管理初始化
    #[cfg(feature = "mm")]
    {
        use harmonic_mm as mm;
        println("[>] Initializing memory management...");
        mm::init();
        println("[✓] Memory management initialized");
    }

    // 5. 进程管理初始化
    #[cfg(feature = "process")]
    {
        use harmonic_process as process;
        println("[>] Initializing process management...");
        process::init();
        println("[✓] Process management initialized");
    }

    // 6. 文件系统初始化（可选）
    #[cfg(feature = "fs")]
    {
        use harmonic_fs as fs;
        println("[>] Initializing filesystem...");
        fs::init();
        println("[✓] Filesystem initialized");
    }

    // 7. 设备驱动初始化
    #[cfg(feature = "driver")]
    {
        use harmonic_driver as driver;
        println("[>] Initializing device drivers...");
        driver::init();
        println("[✓] Device drivers initialized");
    }

    // 8. 网络协议栈初始化（可选）
    #[cfg(feature = "net")]
    {
        use harmonic_net as net;
        println("[>] Initializing network stack...");
        net::init();
        println("[✓] Network stack initialized");
    }

    // 9. 注册系统调用处理器
    #[cfg(feature = "aarch64")]
    {
        use harmonic_syscall as syscall;
        use arch::println;

        // 系统调用处理器实现
        struct KernelSyscallHandler;

        impl syscall::SyscallHandler for KernelSyscallHandler {
            fn handle_syscall(&self, nr: usize, args: &[usize; 6]) -> isize {
                match nr {
                    // Harmonic OS 测试系统调用
                    syscall::nr::harmonic::TEST => {
                        println("[SYSCALL] Test syscall called");
                        0 // 成功
                    }
                    // write 系统调用
                    syscall::nr::WRITE => {
                        let fd = args[0] as i32;
                        let buf = args[1] as *const u8;
                        let count = args[2] as usize;

                        // 简化：只支持写入到 UART (fd=1 或 fd=2)
                        if fd == 1 || fd == 2 {
                            unsafe {
                                let slice = core::slice::from_raw_parts(buf, count);
                                for &byte in slice {
                                    arch::UART.send(byte);
                                }
                            }
                            count as isize
                        } else {
                            println("[SYSCALL] write: unsupported fd");
                            -1 // EBADF
                        }
                    }
                    // exit 系统调用
                    syscall::nr::EXIT => {
                        let error_code = args[0] as i32;
                        println("[SYSCALL] Process exited");
                        loop {
                            arch::halt();
                        }
                    }
                    _ => {
                        println("[SYSCALL] Unknown syscall");
                        -38 // ENOSYS
                    }
                }
            }
        }

        static SYSCALL_HANDLER: KernelSyscallHandler = KernelSyscallHandler;
        unsafe {
            syscall::register_syscall_handler(&SYSCALL_HANDLER);
        }
        println("[✓] System call handler registered");
    }

    // 10. 测试中断处理
    #[cfg(feature = "aarch64")]
    {
        use arch::gic;
        use arch::println;
        // 简单测试：注册一个测试中断处理器
        struct UartHandler;
        impl arch::interrupts::InterruptHandler for UartHandler {
            fn handle(&self, irq: u32) {
                println("[IRQ] Interrupt received:");
                // 简单显示 IRQ 号码
                if irq == gic::irq::UART0 {
                    println("      IRQ: UART0");
                } else {
                    println("      IRQ: unknown");
                }
            }
        }
        static UART_HANDLER: UartHandler = UartHandler;
        unsafe {
            arch::interrupts::register_irq_handler(gic::irq::UART0, &UART_HANDLER);
        }
        println("[✓] Test interrupt handler registered");
    }

    // 11. 启用中断
    println("[>] Enabling interrupts...");
    interrupts::enable();
    println("[✓] Interrupts enabled");

    // 9. 启动用户态服务（如果有的话）
    // TODO: 通过加载 ELF 文件启动用户态服务

    println("");
    println("[✓] Kernel initialization complete!");
    println("");

    // 进入调度循环
    loop {
        arch::halt();
    }
}
