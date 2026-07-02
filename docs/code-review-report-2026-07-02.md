# Code Review Report — code-diff

**Date:** 2026-07-02
**Effort:** high (3+5 angles × 6 candidates → 1-vote verify)
**Scope:** Full working tree (0 commits, all files untracked)

---

## 🔴 正确性 Bug

### 1. `last_diff_pair` 状态不同步 → 文件列表永远为空

**文件:** [`src/app.rs:119, 138`](src/app.rs#L119)
**验证:** CONFIRMED

`refresh_branches` 和 `refresh_commits` 调用 `self.files.clear()` 清空了文件列表，但从未重置 `self.last_diff_pair = None`。而 `refresh_diff` 的入口守卫（第 60-61 行）检查：

```rust
if self.last_diff_pair.as_ref() == Some(&pair) {
    return;
}
```

**故障场景:** 用户加载了 commit A/B，切换分支（files 被清空），再选中相同的 commit 对 → `refresh_diff` 因 `last_diff_pair` 命中而 early return，文件列表永远为空。

**修复:** 在 `refresh_branches` 和 `refresh_commits` 的 `files.clear()` 旁加上 `self.last_diff_pair = None;`。

---

### 2. 二进制文件 UTF-8 解码错误被静默吞掉

**文件:** [`src/app.rs:92-101`](src/app.rs#L92)
**验证:** CONFIRMED

`refresh_diff_content` 的 `match (left, right)` 中，`_ => self.current_diff = None` 分支未设置 `error_message`。UI 上 `selected_file_index.is_some()` 成立时显示 "Reading file content…"——误导用户以为还在加载。

**故障场景:** 用户点击 diff 文件列表中的二进制文件（图片、编译产物）。`file_content` 返回 UTF-8 decode 错误。`_ =>` 分支只清 `current_diff`，不报错。UI 无限显示 "Reading file content…"。

**修复:** 在 `_ => self.current_diff = None` 分支设置 `self.error_message = Some("...")`，具体说明哪个文件/哪个 commit 无法读取。

---

### 3. 出错时数据与错误横幅同时呈现

**文件:** [`src/app.rs:70`](src/app.rs#L70)
**验证:** CONFIRMED

`refresh_diff` 出错时只设 `error_message`，不清理 `self.files`、`self.selected_file_index`、`self.current_diff`。旧文件列表和 diff 内容仍显示在错误横幅下方。

**故障场景:** 仓库路径失效（网络断开、U盘拔出）。`diff_files` 失败 → 红色错误横幅出现，但旧的 file list 和 diff 内容仍留在屏幕上——矛盾状态误导用户。

**修复:** `Err(e)` 分支增加 `self.files.clear(); self.selected_file_index = None; self.current_diff = None;`。

---

### 4. 成功操作后 `error_message` 残留

**文件:** [`src/app.rs:63-71, 134-137`](src/app.rs#L63)
**验证:** CONFIRMED

`refresh_diff` 和 `refresh_commits` 的成功路径未设置 `self.error_message = None`（`refresh_branches` 第 113 行却正确清除了），导致前一次失败的红色错误横幅滞留。

**故障场景:** Git 操作失败 → 红色错误提示。用户修正问题。下一次成功操作完成，但 error_message 未被清除——用户看到错误的红色横幅叠加在正常工作状态上。

**修复:** `refresh_diff` 的 `Ok(f)` 分支和 `refresh_commits` 的 `Ok(c)` 分支增加 `self.error_message = None;`。

---

### 5. DiffOptions 存而不用的死代码

**文件:** [`src/state.rs:57-71`](src/state.rs#L57)
**验证:** CONFIRMED

`DiffOptions { ignore_whitespace, ignore_blank_lines, ignore_formatting }` 三种选项已定义、已存储、有默认值，但实际 diff 调用 `repo.diff_tree_to_tree(..., None)` 硬编码 `None`——这三个字段永远无法影响行为。

**故障场景:** 用户通过未来可能添加的 UI 开关设置 `ignore_whitespace = true`。`diff_tree_to_tree` 始终传 `None`——选项静默失效，用户以为功能坏了。

**修复:** `git_source::diff_files` 需要接收 `DiffOptions` 参数并转换为 `git2::DiffOptions`。在实现前，考虑在 `state.rs` 加注释标记这组字段暂时未使用，或在模块中隐藏它们直到功能就绪。

---

### 6. 文件列表反选区域可能为零高度

**文件:** [`src/view/file_list.rs:30-33`](src/view/file_list.rs#L30)
**验证:** PLAUSIBLE

文件列表填满 ScrollArea 视口后，`ui.available_rect_before_wrap()` 返回零高度矩形，点击空白区域无法取消选中。

---

## 🟡 约定违规（CLAUDE.md）

### 7. `ui()` 方法超长（57 行 vs 30 行上限）

**文件:** [`src/app.rs:142-221`](src/app.rs#L142)
**验证:** CONFIRMED

CLAUDE.md 第 36 行："函数不超过 30 行"。`ui()` 方法有效代码约 57 行（排除空行和纯大括号行），超上限 1.9×。

### 8. Diff 渲染循环嵌套过深（5-8 层 vs 3 层上限）

**文件:** [`src/app.rs:177-214`](src/app.rs#L177)
**验证:** CONFIRMED

CLAUDE.md 第 36 行："缩进不超过 3 层"。嵌套链：`CentralPanel → ScrollArea → columns → for → match → arm → horizontal closure`，至少 5 层。

---

## 🟢 效率问题

### 9. 不必要的 Vec 分配

**文件:** [`src/app.rs:177`](src/app.rs#L177)
**验证:** CONFIRMED

```rust
let changes: Vec<_> = td.iter_all_changes().collect();
for c in &changes { ... }
```

只为线性遍历而收集 `Vec`，可直接 `for c in td.iter_all_changes()` 消除分配。

---

## 修复优先级

1. **#1（最高）** — 一帧就能让用户文件列表永远为空，修复成本极低
2. **#2** — 二进制文件在 diff 工具中常见，静默吞错让用户完全失去方向
3. **#4** — 残留错误横幅是 UI 一致性问题，但与 #2 同根（error_message 清理）
4. **#3** — 出错时显示矛盾状态，与 #1 有一定重叠
5. **#5** — 当前无 UI 暴露这些开关但属于"存了但假装有用"的陷阱
6. **#7, #8** — CLAUDE.md 约定违规，长期应重构但不是功能阻断
7. **#6, #9** — 边缘场景和微优化，优先级最低
