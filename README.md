# rfs (Rust File System)

> 这是一个学习项目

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

---

## 安装

### 从源码编译

```bash
git clone https://github.com/xjuunn/rfs.git
cd rfs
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
└── README.md         # 项目文档
```