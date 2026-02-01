/* AArch64 启动代码 - 处理特权级切换和跳转到 Rust 代码 */

.section .text
.global _entry
_entry:
    /* 读取当前异常级别 */
    mrs     x0, CurrentEL
    and     x0, x0, #0xC        /* 提取位 [3:2] */
    cmp     x0, #0x8            /* 检查是否是 EL2 (0b1000) */
    b.eq    drop_to_el1
    cmp     x0, #0xC            /* 检查是否是 EL3 (0b1100) */
    b.eq    drop_from_el3

already_in_el1:
    /* 已经在 EL1，设置栈指针 */
    ldr     x0, =_stack_end
    mov     sp, x0

    /* 清零 BSS 段 */
    ldr     x0, =__bss_start
    ldr     x1, =__bss_end
    mov     x2, #0
    mov     x3, #0
.clear_bss:
    cmp     x0, x1
    b.ge    .clear_bss_done
    stp     x2, x3, [x0], #16
    b       .clear_bss
.clear_bss_done:

    /* 跳转到 Rust 代码 */
    b       _start

drop_to_el1:
    /* 从 EL2 降到 EL1 */
    /* 配置 HCR_EL2 */
    mrs     x0, HCR_EL2
    orr     x0, x0, #(1 << 31)  /* 设置 RW 位，下级使用 AArch64 */
    msr     HCR_EL2, x0

    /* 配置 SPSR_EL2 */
    mov     x0, #0x5            /* EL1h 模式 */
    msr     SPSR_EL2, x0

    /* 设置返回地址到 _start */
    adr     x0, _start
    msr     ELR_EL2, x0

    /* 执行异常返回到 EL1 */
    eret

drop_from_el3:
    /* 从 EL3 降到 EL2，然后再到 EL1 */
    /* 配置 SCR_EL3 */
    mrs     x0, SCR_EL3
    orr     x0, x0, #0x10       /* 设置 IRQ 位，路由 IRQ 到 EL2 */
    orr     x0, x0, #0x02       /* 设置 RW 位，使用 AArch64 */
    msr     SCR_EL3, x0

    /* 配置 SPSR_EL3 */
    mov     x0, #0x9            /* EL2h 模式 */
    msr     SPSR_EL3, x0

    /* 设置返回地址到 drop_to_el1 */
    adr     x0, drop_to_el1
    msr     ELR_EL3, x0

    /* 执行异常返回到 EL2 */
    eret

/* _start 是 kernel/src/main.rs 中定义的函数 */
/* 这个符号会被链接器解析 */
