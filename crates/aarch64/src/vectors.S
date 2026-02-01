/* AArch64 异常向量表
 *
 * AArch64 要求异常向量表必须：
 * - 2KB 对齐（0x800 字节）
 * - 每个条目128字节（16条指令，每条8字节）
 * - 总共2KB大小
 *
 * 异常向量表布局：
 * Offset | Exception Type                | Source      | State
 * 0x000  | Synchronous                   | Current EL | SP0
 * 0x080  | IRQ                           | Current EL | SP0
 * 0x100  | FIQ                           | Current EL | SP0
 * 0x180  | SError                        | Current EL | SP0
 * 0x200  | Synchronous                   | Current EL | SPx
 * 0x280  | IRQ                           | Current EL | SPx
 * 0x300  | FIQ                           | Current EL | SPx
 * 0x380  | SError                        | Current EL | SPx
 * 0x400  | Synchronous                   | Lower EL   | AArch64
 * 0x480  | IRQ                           | Lower EL   | AArch64
 * 0x500  | FIQ                           | Lower EL   | AArch64
 * 0x580  | SError                        | Lower EL   | AArch64
 * 0x600  | Synchronous                   | Lower EL   | AArch32
 * 0x680  | IRQ                           | Lower EL   | AArch32
 * 0x700  | FIQ                           | Lower EL   | AArch32
 * 0x780  | SError                        | Lower EL   | AArch32
 */

.section .text.vectors
.align 11 /* 2^11 = 2048 字节对齐 */
.global __vectors
__vectors:

/* 异常处理跳板宏 - 使用绝对寻址 */
.macro VECTOR_HANDLER name
    adrp    x16, \name
    add     x16, x16, :lo12:\name
    br      x16
.endm

/* 0x000: Synchronous - Current EL - SP0 */
    VECTOR_HANDLER exception_handler_sync_sp0_el0
    nop
    .rept 14
        nop
    .endr

/* 0x080: IRQ - Current EL - SP0 */
    VECTOR_HANDLER exception_handler_irq_sp0_el0
    nop
    .rept 14
        nop
    .endr

/* 0x100: FIQ - Current EL - SP0 */
    VECTOR_HANDLER exception_handler_fiq_sp0_el0
    nop
    .rept 14
        nop
    .endr

/* 0x180: SError - Current EL - SP0 */
    VECTOR_HANDLER exception_handler_serror_sp0_el0
    nop
    .rept 14
        nop
    .endr

/* 0x200: Synchronous - Current EL - SPx */
    VECTOR_HANDLER exception_handler_sync_spx_el1
    nop
    .rept 14
        nop
    .endr

/* 0x280: IRQ - Current EL - SPx */
    VECTOR_HANDLER exception_handler_irq_spx_el1
    nop
    .rept 14
        nop
    .endr

/* 0x300: FIQ - Current EL - SPx */
    VECTOR_HANDLER exception_handler_fiq_spx_el1
    nop
    .rept 14
        nop
    .endr

/* 0x380: SError - Current EL - SPx */
    VECTOR_HANDLER exception_handler_serror_spx_el1
    nop
    .rept 14
        nop
    .endr

/* 0x400: Synchronous - Lower EL - AArch64 */
    VECTOR_HANDLER exception_handler_sync_lower_aarch64
    nop
    .rept 14
        nop
    .endr

/* 0x480: IRQ - Lower EL - AArch64 */
    VECTOR_HANDLER exception_handler_irq_lower_aarch64
    nop
    .rept 14
        nop
    .endr

/* 0x500: FIQ - Lower EL - AArch64 */
    VECTOR_HANDLER exception_handler_fiq_lower_aarch64
    nop
    .rept 14
        nop
    .endr

/* 0x580: SError - Lower EL - AArch64 */
    VECTOR_HANDLER exception_handler_serror_lower_aarch64
    nop
    .rept 14
        nop
    .endr

/* 0x600: Synchronous - Lower EL - AArch32 */
    VECTOR_HANDLER exception_handler_sync_lower_aarch32
    nop
    .rept 14
        nop
    .endr

/* 0x680: IRQ - Lower EL - AArch32 */
    VECTOR_HANDLER exception_handler_irq_lower_aarch32
    nop
    .rept 14
        nop
    .endr

/* 0x700: FIQ - Lower EL - AArch32 */
    VECTOR_HANDLER exception_handler_fiq_lower_aarch32
    nop
    .rept 14
        nop
    .endr

/* 0x780: SError - Lower EL - AArch32 */
    VECTOR_HANDLER exception_handler_serror_lower_aarch32
    nop
    .rept 14
        nop
    .endr

.size __vectors, . - __vectors
