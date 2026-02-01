//! AArch64 分页管理
//!
//! 实现 AArch64 架构的 4 级页表机制：
//! - PGD (Page Global Directory) - Level 0
//! - PUD (Page Upper Directory) - Level 1
//! - PMD (Page Middle Directory) - Level 2
//! - PTE (Page Table Entry) - Level 3
//!
//! 虚拟地址格式 (48-bit VA):
//! - [47:39] - PGD 索引 (9 bits)
//! - [38:30] - PUD 索引 (9 bits)
//! - [29:21] - PMD 索引 (9 bits)
//! - [20:12] - PTE 索引 (9 bits)
//! - [11:0]  - 页内偏移 (12 bits)

use core::arch::asm;
use core::fmt;

/// 页大小（4KB）
pub const PAGE_SIZE: usize = 4096;

/// 页内偏移掩码
pub const PAGE_OFFSET_MASK: usize = 0xFFF;

/// 每个页表的条目数（512个，每个8字节，正好4KB）
pub const ENTRIES_PER_TABLE: usize = 512;

/// 4KB 页的页掩码
pub const PAGE_MASK: usize = !PAGE_OFFSET_MASK;

/// 虚拟地址位数（48位）
pub const VA_BITS: usize = 48;

/// 物理地址位数（根据实现，假设48位）
pub const PA_BITS: usize = 48;

/// 页表条目标志位
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageTableFlags(u64);

impl PageTableFlags {
    /// 空标志
    pub const fn empty() -> Self {
        Self(0)
    }

    /// 有效位（表示条目有效）
    pub const fn valid() -> Self {
        Self(1 << 0)
    }

    /// 表项位（指向下一级页表）
    pub const fn table() -> Self {
        Self(1 << 1)
    }

    /// 可访问位（用户态可访问）
    pub const fn user() -> Self {
        Self(1 << 6)
    }

    /// 读写权限（只读时清除此位）
    pub const fn writable() -> Self {
        Self(0) // AArch64 默认可写，AP[2] = 0
    }

    /// 只读（设置 AP[2] = 1）
    pub const fn read_only() -> Self {
        Self(1 << 7) // AP[2] = 1
    }

    /// 不可执行（设置 UXN 或 PXN）
    pub const fn no_execute() -> Self {
        Self(1 << 54) // UXN
    }

    /// 设备内存（MAIR idx = 1）
    pub const fn device() -> Self {
        Self(1 << 2) // AF
    }

    /// 正常内存（MAIR idx = 0）
    pub const fn normal() -> Self {
        Self(1 << 2) // AF
    }

    /// 访问标志位（Access Flag）
    pub const fn accessed() -> Self {
        Self(1 << 10)
    }

    /// 脏位（Dirty / Not Dirty）
    pub const fn dirty() -> Self {
        Self(0) // AArch64 没有专门的脏位，使用软件管理
    }

    /// 全局映射（所有地址空间共享）
    pub const fn global() -> Self {
        Self(1 << 11) // nG
    }

    /// 创建内核映射（不可在用户态访问，全局）
    pub const fn kernel() -> Self {
        Self(Self::valid().0)
    }

    /// 创建用户映射（用户态可访问，非全局）
    pub const fn user_mapping() -> Self {
        Self(Self::valid().0 | Self::user().0)
    }

    /// 获取原始位
    pub const fn bits(self) -> Self {
        self
    }

    /// 按位或
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// 检查是否包含某个标志
    pub fn contains(self, flag: Self) -> bool {
        (self.0 & flag.0) != 0
    }
}

impl fmt::Display for PageTableFlags {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Flags({:#x})", self.0)
    }
}

/// 虚拟地址
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct VirtAddr(usize);

impl VirtAddr {
    /// 从 usize 创建虚拟地址
    pub const fn new(addr: usize) -> Self {
        Self(addr)
    }

    /// 获取地址值
    pub const fn as_usize(self) -> usize {
        self.0
    }

    /// 是否页对齐
    pub const fn is_aligned(self) -> bool {
        (self.0 & PAGE_OFFSET_MASK) == 0
    }

    /// 对齐到页边界
    pub const fn align_down(self) -> Self {
        Self(self.0 & PAGE_MASK)
    }

    /// 对齐到下一页
    pub const fn align_up(self) -> Self {
        Self((self.0 + PAGE_OFFSET_MASK) & PAGE_MASK)
    }

    /// 获取页内偏移
    pub const fn page_offset(self) -> usize {
        self.0 & PAGE_OFFSET_MASK
    }

    /// 获取 PGD 索引 (Level 0)
    pub const fn pgd_index(self) -> usize {
        (self.0 >> 39) & 0x1FF
    }

    /// 获取 PUD 索引 (Level 1)
    pub const fn pud_index(self) -> usize {
        (self.0 >> 30) & 0x1FF
    }

    /// 获取 PMD 索引 (Level 2)
    pub const fn pmd_index(self) -> usize {
        (self.0 >> 21) & 0x1FF
    }

    /// 获取 PTE 索引 (Level 3)
    pub const fn pte_index(self) -> usize {
        (self.0 >> 12) & 0x1FF
    }

    /// 转换为可变指针
    pub fn as_mut_ptr<T>(self) -> *mut T {
        self.0 as *mut T
    }
}

/// 物理地址
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct PhysAddr(usize);

impl PhysAddr {
    /// 从 usize 创建物理地址
    pub const fn new(addr: usize) -> Self {
        Self(addr)
    }

    /// 获取地址值
    pub const fn as_usize(self) -> usize {
        self.0
    }

    /// 是否页对齐
    pub const fn is_aligned(self) -> bool {
        (self.0 & PAGE_OFFSET_MASK) == 0
    }

    /// 对齐到页边界
    pub const fn align_down(self) -> Self {
        Self(self.0 & PAGE_MASK)
    }

    /// 对齐到下一页
    pub const fn align_up(self) -> Self {
        Self((self.0 + PAGE_OFFSET_MASK) & PAGE_MASK)
    }
}

/// 页表项（8字节）
#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct PageTableEntry(u64);

impl PageTableEntry {
    /// 创建无效的页表项
    pub const fn new() -> Self {
        Self(0)
    }

    /// 创建页表项
    pub const fn new_page(phys: PhysAddr, flags: PageTableFlags) -> Self {
        Self((phys.as_usize() as u64) | flags.0)
    }

    /// 创建指向下一级页表的表项
    pub const fn new_table(phys: PhysAddr) -> Self {
        Self((phys.as_usize() as u64) | PageTableFlags::valid().0 | PageTableFlags::table().0)
    }

    /// 是否有效
    pub const fn is_valid(self) -> bool {
        (self.0 & 1) != 0
    }

    /// 是否指向下一级页表
    pub const fn is_table(self) -> bool {
        (self.0 & 0x3) == 0x3
    }

    /// 是否指向物理页（块或页）
    pub const fn is_page(self) -> bool {
        self.is_valid() && !self.is_table()
    }

    /// 获取物理地址
    pub const fn addr(self) -> PhysAddr {
        // 物理地址在位 [47:12]，对齐到 4KB
        PhysAddr::new((self.0 as usize) & PAGE_MASK)
    }

    /// 获取标志
    pub const fn flags(self) -> PageTableFlags {
        PageTableFlags(self.0 & 0xFF00000000003FFF)
    }

    /// 设置标志
    pub fn set_flags(&mut self, flags: PageTableFlags) {
        // 保留物理地址，更新标志
        let addr = self.addr();
        self.0 = (addr.as_usize() as u64) | flags.0;
    }

    /// 设置为无效
    pub fn set_invalid(&mut self) {
        self.0 = 0;
    }
}

/// 页表
#[repr(C, align(4096))]
pub struct PageTable {
    entries: [PageTableEntry; ENTRIES_PER_TABLE],
}

impl PageTable {
    /// 创建新的页表
    pub const fn new() -> Self {
        const EMPTY: PageTableEntry = PageTableEntry::new();
        Self { entries: [EMPTY; ENTRIES_PER_TABLE] }
    }

    /// 获取条目
    pub fn entry(&self, index: usize) -> &PageTableEntry {
        &self.entries[index]
    }

    /// 获取可变条目
    pub fn entry_mut(&mut self, index: usize) -> &mut PageTableEntry {
        &mut self.entries[index]
    }

    /// 设置条目
    pub fn set_entry(&mut self, index: usize, entry: PageTableEntry) {
        self.entries[index] = entry;
    }

    /// 清空页表
    pub fn zero(&mut self) {
        for i in 0..ENTRIES_PER_TABLE {
            self.entries[i] = PageTableEntry::new();
        }
    }
}

/// 页表映射器
pub struct PageTableMapper {
    root: *mut PageTable,
}

impl PageTableMapper {
    /// 创建新的页表映射器
    ///
    /// # Safety
    /// - `root` 必须指向有效的页表内存
    pub unsafe fn new(root: *mut PageTable) -> Self {
        Self { root }
    }

    /// 映射虚拟页到物理页
    ///
    /// 创建 4KB 页映射
    ///
    /// # 参数
    /// - `virt`: 虚拟地址
    /// - `phys`: 物理地址
    /// - `flags`: 页表标志
    ///
    /// # Safety
    /// - 必须拥有页表的独占访问权
    /// - 物理地址必须有效
    pub unsafe fn map_page(&mut self, virt: VirtAddr, phys: PhysAddr, flags: PageTableFlags) {
        let pgd_idx = virt.pgd_index();
        let pud_idx = virt.pud_index();
        let pmd_idx = virt.pmd_index();
        let pte_idx = virt.pte_index();

        // 获取或创建 PGD
        let pgd = &mut *self.root;
        let pud = self.get_or_create_table(pgd, pgd_idx);

        // 获取或创建 PUD
        let pmd = self.get_or_create_table(pud, pud_idx);

        // 获取或创建 PMD
        let pte_table = self.get_or_create_table(pmd, pmd_idx);

        // 设置最终的页映射
        let entry = PageTableEntry::new_page(phys, flags);
        (*pte_table).set_entry(pte_idx, entry);

        // 刷新 TLB
        self.flush_tlb(virt);
    }

    /// 取消映射虚拟页
    ///
    /// # Safety
    /// - 必须拥有页表的独占访问权
    pub unsafe fn unmap_page(&mut self, virt: VirtAddr) {
        let pgd_idx = virt.pgd_index();
        let pud_idx = virt.pud_index();
        let pmd_idx = virt.pmd_index();
        let pte_idx = virt.pte_index();

        let pgd = &mut *self.root;

        // 遍历页表层级（使用可变指针）
        if let Some(pud) = self.get_table_mut(pgd, pgd_idx) {
            if let Some(pmd) = self.get_table_mut(pud, pud_idx) {
                if let Some(pte_table) = self.get_table_mut(pmd, pmd_idx) {
                    // 使页表项无效
                    (*pte_table).set_entry(pte_idx, PageTableEntry::new());

                    // 刷新 TLB
                    self.flush_tlb(virt);
                }
            }
        }
    }

    /// 获取虚拟地址对应的物理地址
    pub fn translate(&self, virt: VirtAddr) -> Option<PhysAddr> {
        let pgd_idx = virt.pgd_index();
        let pud_idx = virt.pud_index();
        let pmd_idx = virt.pmd_index();
        let pte_idx = virt.pte_index();

        unsafe {
            let pgd = &*self.root;

            // 遍历页表层级
            let pud = self.get_table(pgd, pgd_idx)?;
            let pmd = self.get_table(pud, pud_idx)?;
            let pte_table = self.get_table(pmd, pmd_idx)?;

            // 获取最终的页表项
            let entry = (*pte_table).entry(pte_idx);

            if entry.is_page() {
                // 返回物理地址 + 页内偏移
                let phys = entry.addr();
                Some(PhysAddr::new(phys.as_usize() + virt.page_offset()))
            } else {
                None
            }
        }
    }

    /// 获取或创建下一级页表
    ///
    /// # Safety
    /// - 必须拥有页表的独占访问权
    unsafe fn get_or_create_table(&mut self, table: *mut PageTable, index: usize) -> *mut PageTable {
        let entry = (*table).entry(index);

        if entry.is_table() {
            // 已存在页表
            entry.addr().as_usize() as *mut PageTable
        } else {
            // 需要创建新的页表
            // TODO: 从物理页分配器分配页
            // 这里暂时使用 panic，后续集成物理页分配器
            panic!("Page table allocation not implemented - need physical page allocator");
        }
    }

    /// 获取下一级页表（只读）
    unsafe fn get_table(&self, table: *const PageTable, index: usize) -> Option<*const PageTable> {
        let entry = (*table).entry(index);

        if entry.is_table() {
            Some(entry.addr().as_usize() as *const PageTable)
        } else {
            None
        }
    }

    /// 获取下一级页表（可变）
    unsafe fn get_table_mut(&mut self, table: *mut PageTable, index: usize) -> Option<*mut PageTable> {
        let entry = (*table).entry(index);

        if entry.is_table() {
            Some(entry.addr().as_usize() as *mut PageTable)
        } else {
            None
        }
    }

    /// 刷新 TLB 条目
    fn flush_tlb(&self, virt: VirtAddr) {
        unsafe {
            asm!(
                "tlbi vae1, {addr}",
                addr = in(reg) (virt.as_usize() >> 12),
                options(nostack)
            );
            asm!("dsb ish", options(nostack, nomem));
            asm!("isb", options(nostack, nomem));
        }
    }

    /// 刷新整个 TLB
    pub fn flush_tlb_all(&self) {
        unsafe {
            asm!("tlbi vmalle1", options(nostack));
            asm!("dsb ish", options(nostack, nomem));
            asm!("isb", options(nostack, nomem));
        }
    }
}

/// 读取当前页表基址寄存器 (TTBR0_EL1 或 TTBR1_EL1)
pub fn read_ttbr0_el1() -> usize {
    let value: usize;
    unsafe {
        asm!(
            "mrs {value}, ttbr0_el1",
            value = out(reg) value,
            options(nostack, nomem)
        );
    }
    value
}

/// 写入页表基址寄存器
///
/// # Safety
/// - `addr` 必须指向有效的页表
pub unsafe fn write_ttbr0_el1(addr: usize) {
    asm!(
        "msr ttbr0_el1, {addr}",
        "isb",
        addr = in(reg) addr,
        options(nostack)
    );
}

/// 读取当前页表基址寄存器 (TTBR1_EL1)
pub fn read_ttbr1_el1() -> usize {
    let value: usize;
    unsafe {
        asm!(
            "mrs {value}, ttbr1_el1",
            value = out(reg) value,
            options(nostack, nomem)
        );
    }
    value
}

/// 写入页表基址寄存器
///
/// # Safety
/// - `addr` 必须指向有效的页表
pub unsafe fn write_ttbr1_el1(addr: usize) {
    asm!(
        "msr ttbr1_el1, {addr}",
        "isb",
        addr = in(reg) addr,
        options(nostack)
    );
}

/// 启用 MMU
///
/// # Safety
/// - 必须已设置好页表
/// - 页表必须包含内核代码和数据的映射
pub unsafe fn enable_mmu() {
    asm!(
        "
        // 读取 SCTLR_EL1
        mrs x8, sctlr_el1

        // 设置 M 位 (bit 0) 启用 MMU
        orr x8, x8, #1

        // 设置 C 位 (bit 2) 启用数据缓存
        orr x8, x8, #4

        // 设置 I 位 (bit 12) 启用指令缓存
        orr x8, x8, #1 << 12

        // 写回 SCTLR_EL1
        msr sctlr_el1, x8

        // 确保修改生效
        isb
        ",
        options(nostack)
    );
}

/// 禁用 MMU
///
/// # Safety
/// - 禁用 MMU 后只能访问物理地址
pub unsafe fn disable_mmu() {
    asm!(
        "
        // 读取 SCTLR_EL1
        mrs x8, sctlr_el1

        // 清除 M 位 (bit 0) 禁用 MMU
        and x8, x8, ~1

        // 写回 SCTLR_EL1
        msr sctlr_el1, x8

        // 确保修改生效
        isb
        ",
        options(nostack)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_size() {
        assert_eq!(PAGE_SIZE, 4096);
    }

    #[test]
    fn test_virt_addr_indices() {
        let addr = VirtAddr::new(0xFFFF_0000_1000_0000);
        assert_eq!(addr.pgd_index(), 0x1FF);
        assert_eq!(addr.pud_index(), 0);
        assert_eq!(addr.pmd_index(), 0);
        assert_eq!(addr.pte_index(), 0);
    }

    #[test]
    fn test_virt_addr_alignment() {
        let addr = VirtAddr::new(0x1000_1234);
        assert_eq!(addr.align_down().as_usize(), 0x1000_1000);
        assert_eq!(addr.align_up().as_usize(), 0x1000_2000);
        assert_eq!(addr.page_offset(), 0x234);
    }

    #[test]
    fn test_page_table_entry() {
        let entry = PageTableEntry::new_page(
            PhysAddr::new(0x1000),
            PageTableFlags::valid()
        );
        assert!(entry.is_valid());
        assert!(!entry.is_table());
        assert!(entry.is_page());
        assert_eq!(entry.addr().as_usize(), 0x1000);
    }
}
