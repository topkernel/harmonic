/* AArch64 链接器脚本 */
OUTPUT_FORMAT(elf64-littleaarch64)
ENTRY(_entry)

/* 内核基址 */
/* QEMU aarch64 virt 平台加载内核到物理地址 0x40000000 */
/* 使用恒等映射，虚拟地址 = 物理地址 */
KERNEL_BASE = 0x40000000;

SECTIONS
{
    /* 内核加载地址 */
    . = KERNEL_BASE;

    /* 代码段 - 包含异常向量表和文本代码 */
    .text ALIGN(4K) : {
        /* 异常向量表必须 2KB 对齐，放在代码段开头 */
        . = ALIGN(2K);
        KEEP(*(.text.vectors))

        /* 其他代码 */
        *(.text .text.*)
    }

    .rodata ALIGN(4K) : {
        *(.rodata .rodata.*)
    }

    .data ALIGN(4K) : {
        *(.data .data.*)
    }

    .bss ALIGN(4K) : {
        *(.bss .bss.*)
        *(COMMON)
    }

    /* 栈空间 - 在 BSS 后分配 64KB */
    .stack (NOLOAD) : {
        . = ALIGN(16K);
        . = . + 64K;
        *(.stack)
    }

    /DISCARD/ : {
        *(.comment .note .note.* .eh_frame*)
    }

    /* 导出符号供汇编代码使用 */
    _stack_end = .;
    __bss_start = ADDR(.bss);
    __bss_end = ADDR(.bss) + SIZEOF(.bss);
}
