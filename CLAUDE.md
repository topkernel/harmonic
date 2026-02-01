# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## 项目概述

Harmonic 是一个纯 Rust 实现的现代化操作系统内核，支持多架构（x86_64、AArch64、RISC-V 64位），保持 POSIX 和 Linux ABI 兼容。

**核心设计理念**：模块化、可组合的组件架构。没有"微内核"或"宏内核"的代码抽象，只有组件的**运行时架构**不同：
- **单体模式**：所有组件编译到同一个地址空间，在内核态运行
- **分离模式**：各组件独立运行在用户态，通过 IPC/系统调用通信

**许可证**: MIT OR Apache-2.0

## 项目结构

```
harmonic/
├── crates/              # 核心组件（独立 crates）
│   ├── arch/           # 架构抽象层
│   ├── mm/             # 内存管理
│   ├── process/        # 进程管理
│   ├── fs/             # 文件系统实现
│   ├── driver/         # 设备驱动
│   ├── syscall/        # 系统调用
│   └── net/            # 网络协议栈实现
│
├── kernel/             # 内核（通过 features 选择包含哪些组件）
├── services/           # 用户态守护进程（可选）
│   ├── fsd/            # 文件系统守护进程
│   └── netd/           # 网络守护进程
│
├── bootloader/         # 引导加载器
├── initrd/             # 初始文件系统工具
├── tools/              # 构建和调试工具
└── docs/               # 文档
```

## 构建命令

### 单体模式（所有组件在内核态）

```bash
# 默认配置（基础功能）
cargo build --release -p harmonic --features x86_64

# 完整配置（包含文件系统和网络）
cargo build --release -p harmonic --features all,x86_64

# AArch64 架构
cargo build --release -p harmonic --features all,aarch64

# RISC-V 架构
cargo build --release -p harmonic --features all,riscv64
```

### 分离模式（类似微内核）

在分离模式下，只编译基础内核，文件系统和网络作为用户态守护进程运行：

```bash
# 1. 编译基础内核（不包含 fs 和 net）
cargo build --release -p harmonic --features x86_64

# 2. 编译用户态守护进程
cargo build --release -p harmonic-fsd
cargo build --release -p harmonic-netd

# 3. 运行时启动：先加载内核，再启动守护进程
```

### 构建独立模块

```bash
# 构建单个模块进行测试
cargo build --release -p harmonic-mm
cargo build --release -p harmonic-process
cargo build --release -p harmonic-fs
```

### 运行测试

```bash
# 测试所有模块
cargo test --workspace

# 测试特定模块
cargo test -p harmonic-mm
cargo test -p harmonic-process
```

### 代码检查

```bash
# 格式化代码
cargo fmt

# Clippy 检查
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## 核心组件说明

### crates/arch - 架构抽象层
提供跨架构的抽象接口，支持 x86_64、AArch64、RISC-V 64位。
- 中断控制
- 处理器控制
- 架构特定初始化

**Features**:
- `x86_64` - x86_64 架构支持
- `aarch64` - AArch64 架构支持
- `riscv64` - RISC-V 64位架构支持

### crates/mm - 内存管理
提供物理内存分配、虚拟内存管理、堆内存分配。
- 伙伴系统物理内存分配器
- 页表管理
- 虚拟内存区域管理
- 堆分配器接口

### crates/process - 进程管理
提供进程、线程、调度器功能。
- 进程控制块（PCB）
- 线程管理
- 调度器
- 进程同步原语

**依赖**: harmonic-mm, harmonic-arch

### crates/fs - 文件系统
提供虚拟文件系统和具体文件系统实现。
- VFS（虚拟文件系统）层
- ext4 兼容实现（重新实现，非 GPL）
- FAT32 文件系统
- 设备文件系统（devfs）
- 管道文件系统

**两种使用模式**:
1. 内核模块：通过 `--features fs` 编译到内核
2. 用户态守护进程：编译为 `harmonic-fsd`，独立运行

### crates/driver - 设备驱动
提供设备驱动框架。
- 设备驱动抽象接口
- PCI 设备扫描
- 块设备驱动
- 字符设备驱动
- 网络设备驱动

### crates/syscall - 系统调用
提供系统调用处理和 ABI 兼容层。
- 原生系统调用接口
- Linux ABI 兼容层
- POSIX 兼容层

**Features**:
- `linux_compat` - 启用 Linux ABI 兼容

### crates/net - 网络协议栈
提供完整的 TCP/IP 协议栈。
- TCP 协议实现
- UDP 协议实现
- IP 协议实现
- 以太网协议实现

**两种使用模式**:
1. 内核模块：通过 `--features net` 编译到内核
2. 用户态守护进程：编译为 `harmonic-netd`，独立运行

## 架构模式说明

### 单体模式（类似传统宏内核）

所有核心组件编译到同一个二进制文件，在内核态运行：

```bash
cargo build --release -p harmonic --features all,x86_64
```

**特点**:
- 高性能（无用户态/内核态切换）
- 开发简单（直接函数调用）
- 适合嵌入式和实时系统

### 分离模式（类似微内核）

只将必要的核心功能编译到内核，其他功能作为用户态服务：

```bash
# 编译内核（不含 fs、net）
cargo build --release -p harmonic --features x86_64

# 编译守护进程
cargo build --release -p harmonic-fsd
cargo build --release -p harmonic-netd
```

**特点**:
- 高可靠性（服务崩溃不影响内核）
- 灵活（可以动态启动/停止服务）
- 安全隔离（服务运行在用户态）

### 混合模式

可以选择性地将某些组件编译为内核模块，某些作为用户态服务：

```bash
# fs 作为内核模块，net 作为用户态守护进程
cargo build --release -p harmonic --features fs,x86_64
cargo build --release -p harmonic-netd
```

## 架构支持

内核通过编译时 feature 选择架构：
- `x86_64` - x86_64 架构（使用 `core::arch::x86_64`）
- `aarch64` - AArch64 架构（使用 `core::arch::aarch64`）
- `riscv64` - RISC-V 64位架构（使用 `core::arch::riscv`）

架构相关代码位于 `crates/arch/src/{arch_name}/`。

## 内联汇编策略

项目使用 Rust 内联汇编（`core::arch::asm!`）而非分离的汇编文件，最小化汇编代码量：

```rust
#[cfg(target_arch = "x86_64")]
pub unsafe fn enable_interrupts() {
    core::arch::asm!("sti", options(nostack));
}
```

## Linux ABI 兼容

系统调用号参考：https://man7.org/linux/man-pages/man2/syscalls.2.html

常见系统调用：
- `0` - read
- `1` - write
- `2` - open
- `3` - close
- `39` - getpid
- `57` - fork
- `60` - exit

## 开发注意事项

### 代码规范
1. **纯 Rust 实现**：核心代码不使用 C 代码，汇编仅通过内联汇编嵌入
2. **模块化设计**：每个 crate 应该独立可测，最小化外部依赖
3. **安全第一**：尽量使用 `#![forbid(unsafe_code)]`，unsafe 代码需有充分注释
4. **架构中立**：通过 cfg 条件编译实现多架构支持
5. **错误处理**：使用 Result 类型，避免 panic（除非在不可恢复的情况下）

### 链接器脚本
每个架构有自己的链接器脚本，位于 `crates/arch/src/{arch_name}/linker.ld`，由 `kernel/build.rs` 自动选择。

### no_std 环境
内核运行在 `no_std` 环境，不使用 Rust 标准库。依赖仅限于 `core` 和 `alloc` crates（通过 `extern crate alloc` 启用）。

### 模块间依赖
模块间依赖通过 Cargo workspace 路径依赖：
```toml
[dependencies]
harmonic-mm = { path = "../mm", optional = true }
harmonic-arch = { path = "../arch" }
```

### 测试策略
- 单元测试：在每个模块内部使用 `#[cfg(test)]`
- 集成测试：创建 tests/ 目录进行集成测试
- 属性测试：使用 proptest crate
- 并发测试：使用 loom crate 进行模型检查

## 添加新功能

### 1. 添加新的核心组件

在 `crates/` 下创建新的 crate：

```bash
mkdir -p crates/new_module
cd crates/new_module
cargo init --lib
```

在工作空间 `Cargo.toml` 中添加：
```toml
members = [
    "crates/new_module",
    # ...
]
```

在 `kernel/Cargo.toml` 中添加可选依赖：
```toml
[dependencies]
harmonic-new_module = { path = "../crates/new_module", optional = true }

[features]
new_module = ["harmonic-new_module"]
```

### 2. 添加新的用户态服务

在 `services/` 下创建新的目录：

```bash
mkdir -p services/new_service
cd services/new_service
cargo init --bin
```

## 故障排查

### 编译错误
- 确保所有依赖 crates 都正确配置
- 检查 features 是否正确启用
- 验证架构 feature 与目标平台匹配

### 链接错误
- 检查链接器脚本路径是否正确
- 确认 build.rs 中的目标架构匹配
- 验证 entry point 函数名是否正确（`_start`）

### 运行时错误
- 检查 panic handler 是否正确实现
- 验证内存初始化顺序
- 确认中断处理程序已正确设置
