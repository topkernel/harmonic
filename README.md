# Harmonic OS

<div align="center">

**纯 Rust 实现的现代化操作系统内核**

[![Rust](https://img.shields.io/badge/Rust-2024.0-orange)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-blue)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-x86__64%20%7C%20AArch64%20%7C%20RISC--V64-lightgrey)]()

</div>

## 简介

Harmonic OS 是一个纯 Rust 实现的现代化操作系统内核，支持多架构（x86_64、AArch64、RISC-V 64位），保持 POSIX 和 Linux ABI 兼容。

### 核心特性

- **模块化组件架构**：每个核心功能都是独立的 crate，独立可测
- **编译时配置**：通过 Cargo features 决定组件的运行模式
- **灵活部署**：同一套代码支持单体模式、分离模式和混合模式
- **多架构支持**：x86_64、AArch64、RISC-V 64位
- **纯 Rust 实现**：核心代码 100% Rust，最小化汇编代码

### 设计理念

Harmonic OS 采用**完全组件化 + 最小内核**的设计理念：

- **组件独立**：每个核心功能都是独立的、可测试的 crate
- **彻底可组合**：几乎所有组件都可以选择在内核态或用户态
- **最小内核**：内核态只保留最基础的机制（中断、上下文切换、系统调用分发）
- **策略用户态化**：进程管理、内存管理、文件系统等都作为可替换的用户态服务

**关键特性**：
- **ProcD**（进程管理器） - 可以是用户态服务
- **MemD**（内存管理器） - 可以是用户态服务
- **DrvMgrD**（设备管理器） - 可以是用户态服务
- **FSD**（文件系统） - 用户态服务
- **NetD**（网络） - 用户态服务

详见 [架构设计文档](docs/design.md)

## 快速开始

### 前置要求

- Rust nightly 工具链
- QEMU 模拟器
- 目标架构工具链（可选）

```bash
# 安装 Rust nightly
rustup default nightly

# 安装 QEMU
# Ubuntu/Debian
sudo apt-get install qemu-system-x86 qemu-system-arm qemu-system-riscv64

# macOS
brew install qemu

# Arch Linux
sudo pacman -S qemu
```

### 编译

#### 1. AArch64 架构（推荐，已可启动）

```bash
# 安装 AArch64 裸机目标
rustup target add aarch64-unknown-none

# 编译内核
cargo build --release --target aarch64-unknown-none -p harmonic --no-default-features --features aarch64

# 或使用启动脚本（编译 + 启动）
./run.sh
```

#### 2. x86_64 架构

```bash
# 安装 x86_64 裸机目标
rustup target add x86_64-unknown-none

# 编译内核
cargo build --release --target x86_64-unknown-none -p harmonic --no-default-features --features x86_64
```

#### 3. RISC-V 64位架构

```bash
# 安装 RISC-V 裸机目标
rustup target add riscv64gc-unknown-none

# 编译内核
cargo build --release --target riscv64gc-unknown-none -p harmonic --no-default-features --features riscv64
```

### 运行

#### AArch64

```bash
# 使用 QEMU 运行
qemu-system-aarch64 \
    -M virt \
    -cpu cortex-a57 \
    -m 1G \
    -nographic \
    -serial mon:stdio \
    -kernel target/aarch64-unknown-none/release/harmonic
```

**预期输出**：
```
Harmonic OS - AArch64 Architecture
Early initialization started...
Early initialization complete!
```

按 `Ctrl+A, X` 退出 QEMU。

#### x86_64

```bash
qemu-system-x86_64 \
    -M q35 \
    -m 1G \
    -nographic \
    -serial mon:stdio \
    -kernel target/x86_64-unknown-none/release/harmonic
```

#### RISC-V

```bash
qemu-system-riscv64 \
    -M virt \
    -m 1G \
    -nographic \
    -serial mon:stdio \
    -bios none \
    -kernel target/riscv64gc-unknown-none/release/harmonic
```

## 测试

### 单元测试

```bash
# 测试所有模块
cargo test --workspace

# 测试特定模块
cargo test -p harmonic-mm
cargo test -p harmonic-process
cargo test -p harmonic-fs
cargo test -p harmonic-driver
cargo test -p harmonic-syscall
cargo test -p harmonic-net
cargo test -p harmonic-arch
```

### 代码检查

```bash
# 格式化代码
cargo fmt

# Clippy 静态分析
cargo clippy --workspace --all-targets --all-features -- -D warnings

# 检查所有目标
cargo check --workspace --all-targets
```

---

## 运行模式

### 最小内核模式（推荐配置）

只保留最基础的机制在内核态，所有核心服务都在用户态：

```bash
# 编译最小内核（只包含 arch 和 syscall）
cargo build --release -p harmonic --no-default-features --features aarch64

# 编译所有用户态服务
cargo build --release -p harmonic-procd    # 进程管理器
cargo build --release -p harmonic-memd      # 内存管理器
cargo build --release -p harmonic-drvmgrd   # 设备管理器
cargo build --release -p harmonic-fsd       # 文件系统
cargo build --release -p harmonic-netd      # 网络服务
```

**特点**：
- ✅ 极高的可靠性和隔离性
- ✅ 内核态代码极少，bug 风险低
- ✅ 服务可以独立升级和替换
- ✅ 灵活的策略定制（可替换调度器、内存分配器等）
- ⚠️ IPC 开销较高

**适用场景**：服务器、高可靠性场景

### 嵌入式模式（所有在内核态）

所有核心组件编译到同一个二进制文件，在内核态运行：

```bash
cargo build --release -p harmonic --features mm,process,driver,fs,net,aarch64
```

**特点**：
- ✅ 最高性能（无用户态/内核态切换）
- ✅ 开发简单（直接函数调用）
- ✅ 内存占用小
- ⚠️ 可靠性较低（组件崩溃影响内核）

**适用场景**：嵌入式系统、实时系统、资源受限环境

### 混合模式

部分组件在内核态，部分在用户态，灵活配置：

```bash
# 示例 1: 内存管理在内核态（性能），其他服务在用户态（灵活性）
cargo build --release -p harmonic --features mm,aarch64
cargo build --release -p harmonic-procd     # 进程管理在用户态
cargo build --release -p harmonic-drvmgrd   # 设备管理在用户态
cargo build --release -p harmonic-fsd       # 文件系统在用户态
cargo build --release -p harmonic-netd      # 网络在用户态

# 示例 2: 进程和设备管理在内核态（实时性），其他在用户态
cargo build --release -p harmonic --features process,driver,aarch64
cargo build --release -p harmonic-memd      # 内存管理在用户态
cargo build --release -p harmonic-fsd       # 文件系统在用户态
cargo build --release -p harmonic-netd      # 网络在用户态
```

**特点**：灵活配置，根据场景平衡性能和可靠性

---

## 用户态服务架构

### 设计理念

Harmonic OS 采用**完全组件化 + 最小内核**的设计理念：

- **内核态只保留机制**：中断处理、上下文切换、系统调用分发、页表管理接口
- **所有策略都在用户态**：进程管理、内存管理、文件系统、网络、设备驱动都作为可替换的用户态服务

这种设计带来极高的可靠性和灵活性：
- ✅ 服务崩溃不会导致内核崩溃
- ✅ 服务可以独立升级和替换
- ✅ 灵活的策略定制（可以替换调度器、内存分配器等）
- ⚠️ IPC 开销较高（可以通过共享内存优化）

### 核心服务

| 服务 | 运行位置 | 职责 | 状态 |
|------|---------|------|------|
| **ProcD** | 用户态（推荐） | 进程管理、线程调度、进程同步 | 🔴 未实现 |
| **MemD** | 用户态（推荐） | 物理内存分配、虚拟内存管理、堆分配策略 | 🔴 未实现 |
| **DrvMgrD** | 用户态（推荐） | 设备管理、驱动加载、设备注册表 | 🔴 未实现 |
| **FSD** | 用户态 | VFS 层、文件系统实现（ext4、FAT32等） | 🔴 未实现 |
| **NetD** | 用户态 | TCP/IP 协议栈、Socket 接口 | 🔴 未实现 |

### 服务启动顺序

```
1. 内核启动 (harmonic)
   ↓
2. DrvMgrD 启动 (设备管理)
   ↓
3. MemD 启动 (内存管理)
   ↓
4. ProcD 启动 (进程管理)
   ↓
5. ProcD 启动其他服务
   ├─→ FSD (文件系统)
   ├─→ NetD (网络)
   └─→ 用户程序
```

---

## 架构支持

| 架构 | 编译状态 | 启动状态 | UART 输出 | 中断支持 |
|------|---------|---------|----------|----------|
| <span style="color: green">✅ AArch64</span> | <span style="color: green">✅</span> | <span style="color: green">✅</span> | <span style="color: green">✅</span> | <span style="color: red">❌</span> |
| <span style="color: orange">⚠️ x86_64</span> | <span style="color: red">❌</span> | <span style="color: red">❌</span> | <span style="color: red">❌</span> | <span style="color: red">❌</span> |
| <span style="color: orange">⚠️ RISC-V</span> | <span style="color: red">❌</span> | <span style="color: red">❌</span> | <span style="color: red">❌</span> | <span style="color: red">❌</span> |

## 模块实现进度

### 内核态必须组件（最小内核）

| 模块 | 状态 | 完成度 | 说明 |
|------|------|--------|------|
| **crates/aarch64** | <span style="color: green">🟢 部分实现</span> | 30% | AArch64 UART、异常向量表、中断框架 |
| **crates/x86_64** | <span style="color: red">🔴 未实现</span> | 0% | x86_64 架构支持 |
| **crates/riscv64** | <span style="color: red">🔴 未实现</span> | 0% | RISC-V 64位架构支持 |
| **crates/syscall** | <span style="color: red">🔴 框架代码</span> | 10% | 系统调用定义、TODO 实现 |

### 用户态核心服务

| 服务 | 运行位置 | 状态 | 完成度 | 说明 |
|------|---------|------|--------|------|
| **ProcD** | 用户态（推荐） | <span style="color: red">🔴 未实现</span> | 0% | 进程管理器、调度策略 |
| **MemD** | 用户态（推荐） | <span style="color: red">🔴 未实现</span> | 0% | 内存管理器、分配策略 |
| **DrvMgrD** | 用户态（推荐） | <span style="color: red">🔴 未实现</span> | 0% | 设备管理器、驱动加载 |
| **FSD** | 用户态 | <span style="color: red">🔴 未实现</span> | 0% | 文件系统服务 |
| **NetD** | 用户态 | <span style="color: red">🔴 未实现</span> | 0% | 网络服务 |

### 内核态可选模块（嵌入式模式）

| 模块 | 状态 | 完成度 | 说明 |
|------|------|--------|------|
| **crates/mm** | <span style="color: red">🔴 框架代码</span> | 5% | 类型定义、TODO 实现 |
| **crates/process** | <span style="color: red">🔴 框架代码</span> | 5% | PCB 定义、TODO 实现 |
| **crates/driver** | <span style="color: red">🔴 框架代码</span> | 5% | 驱动接口、TODO 实现 |
| **crates/fs** | <span style="color: red">🔴 框架代码</span> | 5% | VFS 接口、TODO 实现 |
| **crates/net** | <span style="color: red">🔴 框架代码</span> | 5% | TCP/IP 接口、TODO 实现 |

### 详细功能清单

#### <span style="color: green">✅ crates/aarch64 - AArch64 架构支持</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| UART 输出 | <span style="color: green">✅</span> | PL011 UART 驱动 |
| 异常向量表 | <span style="color: green">✅</span> | 2KB 异常向量表 |
| 中断控制 | <span style="color: orange">⚠️</span> | 框架代码，TODO 实现 |
| 页表管理 | <span style="color: red">❌</span> | TODO |
| 上下文切换 | <span style="color: red">❌</span> | TODO |
| 链接器脚本 | <span style="color: green">✅</span> | QEMU virt 平台 |

#### <span style="color: red">❌ crates/x86_64 - x86_64 架构支持</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| GDT/IDT | <span style="color: red">❌</span> | TODO |
| 中断控制 | <span style="color: red">❌</span> | TODO |
| 页表管理 | <span style="color: red">❌</span> | TODO |
| 上下文切换 | <span style="color: red">❌</span> | TODO |
| 链接器脚本 | <span style="color: orange">⚠️</span> | 模板存在 |

#### <span style="color: red">❌ crates/riscv64 - RISC-V 64位架构支持</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 中断向量表 | <span style="color: red">❌</span> | TODO |
| CSR 访问 | <span style="color: red">❌</span> | TODO |
| 页表管理 (Sv39/Sv48) | <span style="color: red">❌</span> | TODO |
| 上下文切换 | <span style="color: red">❌</span> | TODO |
| 链接器脚本 | <span style="color: orange">⚠️</span> | 模板存在 |

#### <span style="color: red">❌ crates/syscall - 系统调用（内核态必须组件）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 系统调用分发 | <span style="color: red">❌</span> | TODO |
| Linux ABI 兼容 | <span style="color: red">❌</span> | TODO |
| POSIX 兼容层 | <span style="color: red">❌</span> | TODO |
| 服务注册机制 | <span style="color: red">❌</span> | TODO |
| IPC 机制 | <span style="color: red">❌</span> | TODO |

#### <span style="color: red">❌ services/procd - 进程管理器（用户态服务）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 进程控制块 | <span style="color: red">❌</span> | TODO |
| 线程管理 | <span style="color: red">❌</span> | TODO |
| 调度器 | <span style="color: red">❌</span> | TODO |
| 进程同步 | <span style="color: red">❌</span> | TODO |
| ELF 加载器 | <span style="color: red">❌</span> | TODO |

#### <span style="color: red">❌ services/memd - 内存管理器（用户态服务）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 物理内存检测 | <span style="color: red">❌</span> | TODO |
| 物理帧分配器 | <span style="color: red">❌</span> | TODO（伙伴系统） |
| 页表管理 | <span style="color: red">❌</span> | TODO（调用内核接口） |
| 虚拟内存区域 | <span style="color: red">❌</span> | TODO |
| 堆分配器 | <span style="color: red">❌</span> | TODO |

#### <span style="color: red">❌ services/drvmgrd - 设备管理器（用户态服务）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 驱动框架 | <span style="color: red">❌</span> | TODO |
| PCI 设备扫描 | <span style="color: red">❌</span> | TODO |
| 驱动加载 | <span style="color: red">❌</span> | TODO |
| 设备注册表 | <span style="color: red">❌</span> | TODO |

#### <span style="color: red">❌ services/fsd - 文件系统（用户态服务）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| VFS 层 | <span style="color: red">❌</span> | TODO |
| 虚拟文件系统 | <span style="color: red">❌</span> | TODO |
| ext4 支持 | <span style="color: red">❌</span> | TODO |
| FAT32 支持 | <span style="color: red">❌</span> | TODO |
| devfs | <span style="color: red">❌</span> | TODO |
| procfs | <span style="color: red">❌</span> | TODO |

#### <span style="color: red">❌ services/netd - 网络服务（用户态服务）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 以太网层 | <span style="color: red">❌</span> | TODO |
| IP 层 | <span style="color: red">❌</span> | TODO |
| TCP | <span style="color: red">❌</span> | TODO |
| UDP | <span style="color: red">❌</span> | TODO |
| Socket 接口 | <span style="color: red">❌</span> | TODO |

#### <span style="color: orange">⚠️ crates/mm - 内存管理（内核态可选，嵌入式模式）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 物理内存检测 | <span style="color: red">❌</span> | TODO |
| 物理帧分配器 | <span style="color: red">❌</span> | TODO（伙伴系统） |
| 页表管理 | <span style="color: red">❌</span> | TODO |
| 虚拟内存区域 | <span style="color: red">❌</span> | TODO |
| 堆分配器 | <span style="color: red">❌</span> | TODO |

#### <span style="color: orange">⚠️ crates/process - 进程管理（内核态可选，嵌入式模式）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 进程控制块 | <span style="color: red">❌</span> | 类型定义完成 |
| 线程管理 | <span style="color: red">❌</span> | TODO |
| 调度器 | <span style="color: red">❌</span> | TODO |
| 进程同步 | <span style="color: red">❌</span> | TODO |
| ELF 加载器 | <span style="color: red">❌</span> | TODO |

#### <span style="color: orange">⚠️ crates/driver - 设备驱动（内核态可选，嵌入式模式）</span>

| 功能 | 状态 | 说明 |
|------|------|------|
| 驱动框架 | <span style="color: red">❌</span> | TODO |
| PCI 设备扫描 | <span style="color: red">❌</span> | TODO |
| 块设备驱动 | <span style="color: red">❌</span> | TODO |
| 字符设备驱动 | <span style="color: red">❌</span> | TODO |
| 网络设备驱动 | <span style="color: red">❌</span> | TODO |
| 键盘/鼠标驱动 | <span style="color: red">❌</span> | TODO |

## 开发指南

### 项目结构

```
harmonic/
├── crates/              # 核心组件（独立 crates）
│   ├── aarch64/        # AArch64 架构支持 ✅ 部分实现（内核态必须）
│   ├── x86_64/         # x86_64 架构支持 🔴 未实现
│   ├── riscv64/        # RISC-V 64位架构支持 🔴 未实现
│   ├── syscall/        # 系统调用 🔴 框架（内核态必须）
│   ├── mm/             # 内存管理 🔴 框架（内核态可选，嵌入式模式）
│   ├── process/        # 进程管理 🔴 框架（内核态可选，嵌入式模式）
│   ├── driver/         # 设备驱动 🔴 框架（内核态可选，嵌入式模式）
│   ├── fs/             # 文件系统 🔴 框架（内核态可选，嵌入式模式）
│   └── net/            # 网络协议栈 🔴 框架（内核态可选，嵌入式模式）
│
├── kernel/             # 内核主程序
├── services/           # 用户态守护进程（推荐配置）
│   ├── procd/          # 进程管理器守护进程 🔴 未实现
│   ├── memd/           # 内存管理器守护进程 🔴 未实现
│   ├── drvmgrd/        # 设备管理器守护进程 🔴 未实现
│   ├── fsd/            # 文件系统守护进程 🔴 未实现
│   └── netd/           # 网络守护进程 🔴 未实现
│
├── bootloader/         # 引导加载器
├── initrd/             # 初始文件系统工具
├── tools/              # 构建和调试工具
│   ├── build/          # 构建工具
│   └── debug/          # 调试工具
│
├── docs/               # 文档
│   ├── requires.md     # 需求文档
│   └── design.md       # 设计文档
│
├── run.sh              # AArch64 启动脚本
├── Cargo.toml          # Workspace 配置
├── CLAUDE.md           # 开发者指南
└── README.md           # 本文件
```

### 添加新功能

#### 1. 添加新的架构支持

Harmonic OS 采用独立架构 crate 的设计，每个 CPU 架构都是独立的 crate：

```bash
# 1. 创建架构 crate 目录
mkdir -p crates/new_arch
cd crates/new_arch

# 2. 创建库文件
cat > src/lib.rs << 'EOF'
//! NewArch 架构支持 crate
#![no_std]

pub mod interrupts;
pub mod uart;

/// 早期初始化
pub fn init_early() {
    // TODO: 实现架构特定的早期初始化
}

/// 暂停处理器
pub fn halt() {
    // TODO: 实现架构特定的 halt 指令
}
EOF

# 3. 创建 Cargo.toml
cat > Cargo.toml << 'EOF'
[package]
name = "harmonic-new_arch"
version.workspace = true
edition.workspace = true

[dependencies]
log = { workspace = true }
EOF

# 4. 添加到 workspace Cargo.toml
# 在 [workspace.members] 中添加 "crates/new_arch"

# 5. 在 kernel/Cargo.toml 中添加依赖
# [dependencies]
# harmonic-new_arch = { path = "../crates/new_arch", optional = true }
# [features]
# new_arch = ["harmonic-new_arch"]

# 6. 在 kernel/src/main.rs 中添加架构选择
# #[cfg(feature = "new_arch")]
# use harmonic_new_arch as arch;
```

#### 2. 添加新的核心组件

```bash
# 创建新模块
mkdir -p crates/new_module
cd crates/new_module
cargo init --lib

# 编辑 Cargo.toml 添加到 workspace
# 编辑 kernel/Cargo.toml 添加可选依赖
```

#### 3. 实现模块

参考 [CLAUDE.md](CLAUDE.md) 中的开发规范：
1. **纯 Rust 实现**：核心代码不使用 C 代码
2. **模块化设计**：每个 crate 独立可测
3. **安全第一**：尽量减少 unsafe 代码
4. **架构独立**：架构相关代码放在独立的架构 crate 中

### 贡献指南

1. Fork 项目
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启 Pull Request

详见 [CONTRIBUTING.md](CONTRIBUTING.md)

## 文档

- [架构设计文档](docs/design.md) - 详细的架构设计说明
- [开发者指南](CLAUDE.md) - 面向开发者的详细指南

## 许可证

本项目采用 MIT OR Apache-2.0 双重许可证。详见 [LICENSE](LICENSE) 文件。

## 致谢

- [Rust OSDev Community](https://rust-osdev.com/) - Rust OS 开发资源
- [Phil Opp's Blog](https://os.phil-opp.com/) - Rust OS 开发教程
- [Redox](https://github.com/redox-os/redox) - 纯 Rust 操作系统
- [Theseus OS](https://github.com/theseus-os/Theseus) - 研究型 Rust OS

## 联系方式

- Issues: [GitHub Issues](https://github.com/harmonic-os/harmonic/issues)
- Discussions: [GitHub Discussions](https://github.com/harmonic-os/harmonic/discussions)

---

## 路线图

### Phase 1: 核心基础设施（进行中）

- [x] AArch64 架构支持
- [x] UART 串口输出
- [x] 异常向量表
- [ ] 系统调用接口与分发
- [ ] 用户态服务启动机制
- [ ] 服务间通信（IPC）机制

### Phase 2: 用户态核心服务

- [ ] **ProcD** - 进程管理器服务
- [ ] **MemD** - 内存管理器服务
- [ ] **DrvMgrD** - 设备管理器服务
- [ ] 设备驱动框架
- [ ] 块设备驱动
- [ ] 字符设备驱动

### Phase 3: 文件系统与网络

- [ ] **FSD** - 文件系统服务
  - [ ] VFS 层
  - [ ] ext4 支持
  - [ ] FAT32 支持
  - [ ] devfs、procfs
- [ ] **NetD** - 网络服务
  - [ ] TCP/IP 协议栈
  - [ ] Socket 接口
  - [ ] 以太网驱动

### Phase 4: 生产就绪

- [ ] 性能优化
  - [ ] IPC 路径优化（共享内存、零拷贝）
  - [ ] 系统调用路径优化
- [ ] 安全加固
- [ ] 稳定性测试
- [ ] 文档完善
- [ ] 多架构支持完善（x86_64、RISC-V）

---

<div align="center">

**注意**: 本项目正在积极开发中，许多功能尚未实现。欢迎贡献！

Made with ❤️ by Harmonic OS Team

</div>
