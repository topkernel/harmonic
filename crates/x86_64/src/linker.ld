/* x86_64 链接器脚本 */
OUTPUT_FORMAT(elf64-x86-64)
ENTRY(kmain)

/* 内核虚拟基址（高半内核） */
KERNEL_BASE = 0xFFFFFFFF80000000;

SECTIONS
{
    /* 从物理地址 1MB 开始，映射到 KERNEL_BASE */
    . = 0x100000;

    .boot : {
        *(.boot)
    }

    /* 将虚拟地址设置为内核基址 */
    . += KERNEL_BASE - 0x100000;

    .text ALIGN(4K) : AT(ADDR(.text) - KERNEL_BASE) {
        *(.text .text.*)
    }

    .rodata ALIGN(4K) : AT(ADDR(.rodata) - KERNEL_BASE) {
        *(.rodata .rodata.*)
    }

    .data ALIGN(4K) : AT(ADDR(.data) - KERNEL_BASE) {
        *(.data .data.*)
    }

    .bss ALIGN(4K) : AT(ADDR(.bss) - KERNEL_BASE) {
        *(.bss .bss.*)
        *(COMMON)
    }

    /* 栈空间 */
    .stack ALIGN(4K) : AT(ADDR(.stack) - KERNEL_BASE) {
        . = 16K;
        *(.stack)
    }

    /DISCARD/ : {
        *(.comment .note .note.* .eh_frame*)
    }
}
