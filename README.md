# rfs-pro (Rust File System Pro)

<p align="center">
  <img src="https://img.shields.io/badge/Rust-1.75+-dea584?style=flat-square&logo=rust" alt="Rust Version">
  <img src="https://img.shields.io/badge/Status-Building-ffc107" alt="Status">
  <img src="https://img.shields.io/badge/License-MIT-green" alt="License">
</p>

> 一个基于 Rust 的高性能命令行文件管理工具，提供比传统 `ls / rm / mv` 更强大的能力。

---

## 特性

- ⚡ **高性能** - 使用 Rust 原生并发，性能优于传统 shell 工具
- 🔍 **强大的搜索** - 支持按名称、大小、时间、类型等多条件搜索
- 📦 **批量操作** - 支持通配符批量重命名、删除、移动
- 🌳 **树形展示** - 直观显示目录结构
- 🔔 **文件监听** - 实时监控文件变化
- 🔄 **撤销功能** - 撤销误操作

---

## 功能概览

| 命令 | 描述 |
|------|------|
| `rfs ls` | 列出目录内容 |
| `rfs tree` | 树形显示目录结构 |
| `rfs find` | 高级文件搜索 |
| `rfs mkdir` | 创建目录 |
| `rfs touch` | 创建空文件 |
| `rfs rm` | 删除文件/目录 |
| `rfs mv` | 重命名/移动 |
| `rfs du` | 统计目录大小 |
| `rfs stat` | 查看文件详情 |
| `rfs watch` | 监听文件变化 |

---

## 安装

### 从源码编译

```bash
git clone https://github.com/yourusername/rfs-pro.git
cd rfs-pro
cargo install --path .
```

### 快速开始

```bash
# 列出当前目录
rfs ls

# 树形显示（限制深度）
rfs tree --depth 3

# 搜索 .rs 文件
rfs find . name=*.rs

# 按大小搜索（大于 1MB）
rfs find . size>1MB

# 统计目录大小
rfs du .

# 批量删除
rfs rm "*.log"
```

---

## 项目结构

```
Rfs/
├── src/
│   ├── cli/          # 命令行解析（clap）
│   ├── app/          # 命令调度（Command Dispatcher）
│   ├── domain/       # 核心业务逻辑
│   ├── infra/        # 文件系统操作封装
│   └── utils/        # 工具函数
├── Cargo.toml
├── TODO.md           # 学习任务列表
└── README.md         # 项目文档
```

---

## 架构设计

采用**分层架构 + 命令模式**：

```
CLI 层（clap）
    ↓
应用层（Command Dispatcher）
    ↓
领域层（文件操作逻辑）
    ↓
基础设施层（std::fs / OS）
```

### 核心设计原则

1. **Trait 抽象** - 使用 trait 定义文件系统操作接口，便于扩展和测试
2. **命令模式** - 每个命令独立实现，便于维护和扩展
3. **Pipeline** - 搜索操作采用 WalkDir → Filter → Output 模式

---

## 开发计划

详见 [TODO.md](./TODO.md)

- **阶段一**: 项目骨架与基础架构
- **阶段二**: 基础文件操作（MVP）
- **阶段三**: 增强功能
- **阶段四**: 批量操作与性能
- **阶段五**: 进阶功能
- **阶段六**: 高级特性（插件系统、TUI）
- **阶段七**: 测试与发布

---

## 技术栈

| 类型 | 技术 |
|------|------|
| CLI | clap |
| 错误处理 | anyhow + thiserror |
| 日志 | tracing |
| 遍历 | walkdir |
| 匹配 | glob + regex |
| 并发 | rayon |
| 文件监听 | notify |
| 输出 | colored |

---

## 贡献

欢迎提交 Issue 和 Pull Request！

---

## 许可证

MIT License - 详见 [LICENSE](./LICENSE)

---

## 学习资源

- [The Rust Book](https://doc.rust-lang.org/book/)
- [clap 文档](https://docs.rs/clap/)
- [walkdir 文档](https://docs.rs/walkdir/)