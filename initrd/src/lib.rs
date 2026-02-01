//! Harmonic 初始内存文件系统构建工具
//!
//! 用于构建 initrd 镜像

use std::io::Write;
use std::path::Path;

/// initrd 构建器
pub struct InitrdBuilder {
    entries: Vec<InitrdEntry>,
}

/// initrd 条目
struct InitrdEntry {
    path: String,
    data: Vec<u8>,
    mode: u32,
}

impl InitrdBuilder {
    /// 创建新的 initrd 构建器
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// 添加文件到 initrd
    pub fn add_file<P: AsRef<Path>>(&mut self, path: P, data: Vec<u8>, mode: u32) {
        self.entries.push(InitrdEntry {
            path: path.as_ref().to_string_lossy().to_string(),
            data,
            mode,
        });
    }

    /// 构建 initrd 镜像
    pub fn build<W: Write>(&self, writer: &mut W) -> std::io::Result<()> {
        // TODO: 实现具体的 initrd 格式
        // 可以使用简单的自定义格式或兼容 cpio/tar 格式
        for entry in &self.entries {
            writer.write_all(entry.path.as_bytes())?;
            writer.write_all(&entry.data)?;
        }
        Ok(())
    }
}

impl Default for InitrdBuilder {
    fn default() -> Self {
        Self::new()
    }
}
