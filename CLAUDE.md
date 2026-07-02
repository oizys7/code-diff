# code-diff

类 IDEA 的并排差异对比桌面工具，支持 Git 模式（不同分支/提交）和文件夹模式（递归目录对比）。

## 技术栈

- Rust edition 2024
- GUI: eframe 0.35 / egui 0.35（即时模式）
- 文件对话框: rfd 0.15
- Git 集成: git2 0.20（libgit2 绑定）
- Diff 引擎: similar 2.7（行级差异）

## 项目状态

早期开发阶段。当前是 **Git 模式可用**（选择仓库→分支→提交→对比文件列表→查看差异），**文件夹模式只有 UI 骨架**。参见 `AGENTS.md` 了解完整设计意图，但已实现的代码可能与设计文档有出入。

## 已实现的源文件

- [`src/main.rs`](src/main.rs) — 窗口启动入口，字体初始化
- [`src/app.rs`](src/app.rs) — `App` 状态 + `eframe::App` UI 编排（diff 渲染逻辑目前内联在此）
- [`src/state.rs`](src/state.rs) — 共享类型（`Mode`, `FileStatus`, `DiffFile`, `GitConfig`, `DiffOptions`）
- [`src/git_source.rs`](src/git_source.rs) — git2 封装：列举分支/提交、双树 diff、提取文件内容
- [`src/view/source_selector.rs`](src/view/source_selector.rs) — 数据源选择面板（Git/文件夹模式切换）
- [`src/view/file_list.rs`](src/view/file_list.rs) — 文件导航列表（新增/修改/删除状态）

## 开发命令

```sh
cargo run    # 启动应用
cargo check  # 快速编译检查
cargo build  # 完整构建
```

## 关键约定

- 函数不超过 30 行，缩进不超过 3 层
- 命名即文档：`fn diff_between_commits()` 可以，`fn process()` 不行
- `expect("原因")` 优先于 `unwrap()`，除非错误路径是预期路径
- 不做防御性编程：信任上游数据就 `unwrap()`，不信任就显式处理
- 不加新依赖，除非确认过（当前基线：eframe + egui + rfd + git2 + similar）
- 默认不写注释，除非代码无法表达"为什么"

## 遵循rust编码风格

- 生成的代码必须符合惯用 Rust（Idiomatic Rust）风格，并遵循 Rust 官方 Style Guide。
- 使用符合 Rust 社区习惯的命名、模块组织、错误处理和所有权设计。
- 文档注释统一使用 Rustdoc 风格（///、//!），必要时提供示例和参数说明。
- 对外 API 应符合 Rust 社区设计习惯，保证接口清晰、一致且易于使用，优先采用标准库和生态系统中的通用模式，而不是其他语言的设计风格。

## 已知问题

- [`src/app.rs`](src/app.rs) 当前编译有语法错误（括号不匹配），属于开发中未完成状态
- 文件夹模式（`Mode::Folder`）选择目录后无后续逻辑
- `DiffOptions`（ignore_whitespace / ignore_blank_lines / ignore_formatting）已在 `state.rs` 定义但尚未使用
- diff 渲染目前内联在 [`app.rs:167-214`](src/app.rs#L167-L214)，尚未拆分为独立的 `diff_panel` 模块
