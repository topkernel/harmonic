//! AArch64 PL011 UART 驱动
//!
//! QEMU aarch64 使用 PL011 UART，位于 0x09000000

/// PL011 UART 基地址（QEMU aarch64 virt 平台）
const UART_BASE: usize = 0x0900_0000;

/// UART 寄存器偏移
const UART_DR: usize = 0x000;  // 数据寄存器
const UART_FR: usize = 0x018;  // 标志寄存器

/// UART 标志寄存器位
const FR_TXFF: u8 = 1 << 5;  // 发送缓冲区满

/// PL011 UART 驱动
pub struct Uart;

impl Uart {
    /// 创建新的 UART 驱动实例
    pub const fn new() -> Self {
        Self
    }

    /// 发送一个字节
    pub fn send(&self, byte: u8) {
        // 等待发送缓冲区不为满
        while Self::flags() & FR_TXFF != 0 {
            core::hint::spin_loop();
        }

        // 写入数据寄存器
        unsafe {
            core::ptr::write_volatile((UART_BASE + UART_DR) as *mut u8, byte);
        }
    }

    /// 读取标志寄存器
    fn flags() -> u8 {
        unsafe {
            core::ptr::read_volatile((UART_BASE + UART_FR) as *const u8)
        }
    }

    /// 写入字符串
    pub fn write_str(&self, s: &str) {
        for byte in s.bytes() {
            if byte == b'\n' {
                self.send(b'\r');  // LF 前插入 CR
            }
            self.send(byte);
        }
    }
}

/// 全局 UART 实例
pub static UART: Uart = Uart;

/// 打印字符串
pub fn print(s: &str) {
    UART.write_str(s);
}

/// 打印并换行
pub fn println(s: &str) {
    UART.write_str(s);
    UART.send(b'\n');
}
