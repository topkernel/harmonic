/* RISC-V 64位链接器脚本 */
OUTPUT_FORMAT(elf64-littleriscv)
ENTRY(kmain)

/* 内核虚拟基址（Sv48 页表） */
KERNEL_BASE = 0xFFFFFE0000000000;

SECTIONS
{
    /* 从物理地址 2MB 开始 */
    . = 0x200000;

    .boot : {
        *(.boot)
    }

    /* 将虚拟地址设置为内核基址 */
    . += KERNEL_BASE - 0x200000;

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

    .stack ALIGN(4K) : AT(ADDR(.stack) - KERNEL_BASE) {
        . = 64K;
        *(.stack)
    }

    /DISCARD/ : {
        *(.comment .note .note.* .eh_frame*)
    }
}
