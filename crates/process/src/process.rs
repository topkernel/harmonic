//! 进程和用户态服务加载
//!
//! 提供 ELF64 文件加载和用户进程创建功能

use harmonic_aarch64::paging::{VirtAddr, PhysAddr, PageTable, PageTableMapper, PageTableFlags, PAGE_SIZE};
use harmonic_mm::allocator::allocate_frame;
use harmonic_aarch64::Context;
use harmonic_aarch64::println;
use core::ptr;

/// ELF64 文件头
#[repr(C)]
#[derive(Debug)]
pub struct Elf64Ehdr {
    /// ELF 魔数
    pub e_ident: [u8; 16],
    /// 文件类型
    pub e_type: u16,
    /// 机器类型
    pub e_machine: u16,
    /// 版本
    pub e_version: u32,
    /// 入口地址
    pub e_entry: u64,
    /// 程序头表偏移
    pub e_phoff: u64,
    /// 节头表偏移
    pub e_shoff: u64,
    /// 处理器特定标志
    pub e_flags: u32,
    /// ELF 头大小
    pub e_ehsize: u16,
    /// 程序头表条目大小
    pub e_phentsize: u16,
    /// 程序头表条目数
    pub e_phnum: u16,
    /// 节头表条目大小
    pub e_shentsize: u16,
    /// 节头表条目数
    pub e_shnum: u16,
    /// 节头字符串表索引
    pub e_shstrndx: u16,
}

/// ELF64 程序头
#[repr(C)]
#[derive(Debug)]
pub struct Elf64Phdr {
    /// 段类型
    pub p_type: u32,
    /// 段标志
    pub p_flags: u32,
    /// 段在文件中的偏移
    pub p_offset: u64,
    /// 段在虚拟地址中的地址
    pub p_vaddr: u64,
    /// 段在物理地址中的地址
    pub p_paddr: u64,
    /// 段在文件中的大小
    pub p_filesz: u64,
    /// 段在内存中的大小
    pub p_memsz: u64,
    /// 段对齐
    pub p_align: u64,
}

/// 程序头类型
pub mod pt {
    /// 可忽略的段
    pub const NULL: u32 = 0;
    /// 可加载的段
    pub const LOAD: u32 = 1;
    /// 动态链接信息
    pub const DYNAMIC: u32 = 2;
    /// 解释器信息
    pub const INTERP: u32 = 3;
    /// 注释信息
    pub const NOTE: u32 = 4;
    /// 独占程序头
    pub const SHLIB: u32 = 5;
    /// 程序头表
    pub const PHDR: u32 = 6;
}

/// 段标志
pub mod pf {
    /// 可执行
    pub const X: u32 = 1;
    /// 可写
    pub const W: u32 = 2;
    /// 可读
    pub const R: u32 = 4;
}

/// ELF 类型和常量
pub mod elf {
    /// ELF 魔数
    pub const MAGIC: [u8; 4] = [0x7f, b'E', b'L', b'F'];

    /// 64位 ELF
    pub const CLASS_64: u8 = 2;

    /// 小端序
    pub const DATA_LITTLE: u8 = 1;

    /// ELF 版本
    pub const VERSION_CURRENT: u8 = 1;

    /// 可执行文件
    pub const ET_EXEC: u16 = 2;

    /// AArch64 架构
    pub const EM_AARCH64: u16 = 183;
}

/// 用户进程
pub struct Process {
    /// 进程 ID
    pub pid: usize,
    /// 页表基址
    pub page_table: *mut PageTable,
    /// 用户上下文
    pub context: Context,
    /// 入口地址
    pub entry_point: VirtAddr,
    /// 用户栈顶
    pub user_stack_top: VirtAddr,
    /// 内核栈顶
    pub kernel_stack_top: VirtAddr,
}

impl Process {
    /// 创建新进程（从 ELF 加载）
    ///
    /// # 参数
    /// - `pid`: 进程 ID
    /// - `elf_data`: ELF 文件数据
    /// - `user_stack_base`: 用户栈基址
    /// - `kernel_stack_top`: 内核栈顶
    ///
    /// # Safety
    /// - `elf_data` 必须指向有效的 ELF64 文件
    /// - 内存必须足够
    pub unsafe fn from_elf(
        pid: usize,
        elf_data: &[u8],
        user_stack_base: usize,
        kernel_stack_top: usize,
    ) -> Option<Self> {
        // 1. 解析 ELF 头
        let ehdr = ptr::read(elf_data.as_ptr() as *const Elf64Ehdr);

        // 验证 ELF 魔数
        if ehdr.e_ident[0..4] != elf::MAGIC {
            println("[PROCESS] Invalid ELF magic");
            return None;
        }

        // 验证 64位
        if ehdr.e_ident[4] != elf::CLASS_64 {
            println("[PROCESS] Not a 64-bit ELF");
            return None;
        }

        // 验证架构
        if ehdr.e_type != elf::ET_EXEC {
            println("[PROCESS] Not an executable");
            return None;
        }

        // 验证机器类型
        if ehdr.e_machine != elf::EM_AARCH64 {
            println("[PROCESS] Not AArch64");
            return None;
        }

        println("[PROCESS] Loading ELF file");

        // 2. 创建页表
        let page_table_frame = allocate_frame()?;
        let page_table_addr = page_table_frame.start_address();
        let page_table = page_table_addr as *mut PageTable;

        // 初始化页表（清零）
        (*page_table).zero();

        // 3. 加载程序段
        let phdr_start = elf_data.as_ptr().add(ehdr.e_phoff as usize) as *const Elf64Phdr;

        for i in 0..ehdr.e_phnum {
            let phdr = ptr::read(phdr_start.add(i as usize));

            if phdr.p_type == pt::LOAD {
                println("[PROCESS] Loading segment");

                // 加载段到内存
                Self::load_segment(
                    page_table,
                    &elf_data,
                    &phdr,
                );
            }
        }

        // 4. 设置用户栈
        let user_stack_top = VirtAddr::new(user_stack_base + 0x1000); // 4KB 栈
        Self::setup_user_stack(page_table, user_stack_top);

        // 5. 创建初始上下文（将在从内核返回用户态时使用）
        let entry_point = VirtAddr::new(ehdr.e_entry as usize);
        let context = Self::create_user_context(entry_point, user_stack_top, kernel_stack_top);

        Some(Process {
            pid,
            page_table,
            context,
            entry_point,
            user_stack_top,
            kernel_stack_top: VirtAddr::new(kernel_stack_top),
        })
    }

    /// 加载程序段
    ///
    /// # Safety
    /// - `page_table` 必须有效
    /// - `elf_data` 必须包含完整的段数据
    unsafe fn load_segment(
        page_table: *mut PageTable,
        elf_data: &[u8],
        phdr: &Elf64Phdr,
    ) {
        let mut mapper = PageTableMapper::new(page_table);

        let virt_start = VirtAddr::new(phdr.p_vaddr as usize);
        let virt_end = VirtAddr::new(phdr.p_vaddr as usize + phdr.p_memsz as usize);

        // 确定段的页面权限
        let mut flags = PageTableFlags::valid().bits();

        if phdr.p_flags & pf::R != 0 {
            flags = flags.union(PageTableFlags::valid());
        }
        if phdr.p_flags & pf::W != 0 {
            // 可写段（不使用 readonly）
        } else {
            flags = flags.union(PageTableFlags::read_only());
        }
        if phdr.p_flags & pf::X == 0 {
            flags = flags.union(PageTableFlags::no_execute());
        }
        if phdr.p_flags & pf::W != 0 {
            // 用户可写
            flags = flags.union(PageTableFlags::user());
        }

        // 逐页映射和加载
        let mut current_virt = virt_start.align_down();
        let end_virt = virt_end.align_up();

        while current_virt < end_virt {
            // 分配物理页
            if let Some(phys_frame) = allocate_frame() {
                let phys_addr = phys_frame.start_address();

                // 清零物理页
                let page_ptr = phys_addr as *mut u8;
                for i in 0..PAGE_SIZE {
                    *page_ptr.add(i) = 0;
                }

                // 计算 ELF 文件中的数据偏移
                let file_offset = if current_virt < virt_start {
                    0
                } else {
                    current_virt.as_usize() - virt_start.as_usize()
                };

                let file_end = phdr.p_filesz as usize;
                let copy_size = core::cmp::min(PAGE_SIZE, file_end.saturating_sub(file_offset));

                // 从 ELF 文件复制数据
                if copy_size > 0 && file_offset < file_end {
                    let src_start = phdr.p_offset as usize + file_offset;
                    let src_end = src_start + copy_size;

                    if src_end <= elf_data.len() {
                        let src_ptr = elf_data.as_ptr().add(src_start);
                        ptr::copy_nonoverlapping(src_ptr, page_ptr, copy_size);
                    }
                }

                // 映射页
                mapper.map_page(current_virt, PhysAddr::new(phys_addr), flags);

                println("[PROCESS] Mapped page");
            } else {
                println("[PROCESS] Failed to allocate frame for segment");
                break;
            }

            current_virt = VirtAddr::new(current_virt.as_usize() + PAGE_SIZE);
        }
    }

    /// 设置用户栈
    ///
    /// # Safety
    /// - `page_table` 必须有效
    unsafe fn setup_user_stack(page_table: *mut PageTable, stack_top: VirtAddr) {
        let mut mapper = PageTableMapper::new(page_table);

        // 分配一页作为用户栈
        if let Some(phys_frame) = allocate_frame() {
            let stack_addr = stack_top.align_down();
            let phys_addr = phys_frame.start_address();

            // 用户栈标志：可读写、用户态、不可执行
            let flags = PageTableFlags::user_mapping();

            mapper.map_page(stack_addr, PhysAddr::new(phys_addr), flags);

            println("[PROCESS] Mapped user stack");
        }
    }

    /// 创建用户态入口上下文
    ///
    /// 这个上下文将在从内核切换到用户态时使用
    fn create_user_context(
        entry_point: VirtAddr,
        user_stack_top: VirtAddr,
        kernel_stack_top: usize,
    ) -> Context {
        // 使用专用的用户态上下文创建方法
        Context::new_user(entry_point.as_usize(), kernel_stack_top, user_stack_top.as_usize())
    }

    /// 获取进程页表
    pub fn page_table(&self) -> *mut PageTable {
        self.page_table
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_elf_types() {
        assert_eq!(core::mem::size_of::<Elf64Ehdr>(), 64);
        assert_eq!(core::mem::size_of::<Elf64Phdr>(), 56);
    }

    #[test]
    fn test_elf_magic() {
        assert_eq!(elf::MAGIC, [0x7f, b'E', b'L', b'F']);
    }
}
