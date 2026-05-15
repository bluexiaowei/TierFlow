//! 通过 **`easytier-core` 子进程** 嵌入 EasyTier。
//! 若以源码嵌入 `easytier` crate，需额外工具链（protoc / LLVM / 7z），默认使用已安装的 `easytier-core` 二进制。

pub mod releases;
pub mod runner;
