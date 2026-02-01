#!/bin/bash
# Harmonic OS QEMU 启动脚本 (AArch64)

set -e

# 颜色输出
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 目标三元组
TARGET="aarch64-unknown-none"

echo -e "${GREEN}Building Harmonic OS kernel for aarch64...${NC}"
# 只构建内核，不启用需要 std 的依赖
cargo build --release --target "$TARGET" -p harmonic --no-default-features --features aarch64

echo -e "${GREEN}Starting QEMU aarch64...${NC}"
echo -e "${YELLOW}Press Ctrl+A, X to exit QEMU${NC}"

# QEMU aarch64 virt 平台
# -M virt: 使用 virt 平台（AArch64 标准虚拟机平台）
# -cpu cortex-a57: 使用 Cortex-A57 CPU
# -m 1G: 分配 1GB 内存
# -nographic: 使用串口控制台
# -serial mon:stdio: 将串口重定向到标准输入输出
# -kernel: 加载内核镜像

qemu-system-aarch64 \
    -M virt \
    -cpu cortex-a57 \
    -m 1G \
    -nographic \
    -serial mon:stdio \
    -kernel "target/$TARGET/release/harmonic"
