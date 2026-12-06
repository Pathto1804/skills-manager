# 核心数据模型与同步流程

## 1. SQLite 核心表结构（`migrations.rs` `LATEST_VERSION = 9`）

- `skills`：中央仓库技能主表（`id`、`name`、`source_type`、`source_ref`、`source_revision`、`remote_revision`、`central_path`、`content_hash`、`update_status` 等）。
- `skill_targets`：全局 Agent 部署记录表（`(skill_id, tool)` 唯一，`target_path`、`mode`、`status`、`source_hash`）。
- `scenarios` / `scenario_skills` / `scenario_skill_tools` / `active_scenario`：Preset（内部仍称 Scenario）定义、成员关系及 per-skill per-tool 开关。
- `skill_tags`：技能标签多对多映射。
- `projects`：项目工作区（`project`）与独立链接工作区（`linked`）配置。
- `discovered_skills`、`settings`、`skillssh_cache`：本地扫描缓存、应用配置（敏感键如 `proxy_url`、`git_backup_remote_url` 经 AES-256-GCM 加密存储）与市场缓存。

## 2. 双写真理源：DB 与 `.skills-manager/` 元数据

```text
用户/CLI 修改技能、标签、预设或工具开关
   |
   +--> 更新 SQLite (skill_store.rs)
   +--> 同步写入 <skills_dir>/.skills-manager/ (sync_metadata.rs)
           - schema.json
           - skills/*.json
           - scenarios/*.json
```

- **启动重索引（`app_state.rs`）**：只要检测到 `.skills-manager/` 元数据，启动时就会执行 `sync_metadata::reindex_from_metadata` 用磁盘元数据校准 SQLite。
- **保护机制**：若元数据 `skills/` 为空但中央仓库实际存在 Skill 目录，且 SQLite 库完好（`db_library_is_intact`），则拒绝清空库并从 SQLite 重建元数据；任何持久化功能若遗漏写入 `sync_metadata`，将在下次启动时被覆盖还原。

## 3. 部署与清理安全机制（`sync_engine.rs` & `scenario_service.rs`）

1. **防重叠守卫**：`ensure_dst_not_inside_src` 阻止源与目标相同、相互包含导致的无限递归复制或误删源目录。
2. **目标状态分类（`TargetState`）**：通过 `symlink_metadata` 判定目标为 `Absent`、`LinkToSource`、`ForeignLink`、`RealDir` 或 `RealFile`（绝不直接用会穿透链接的 `is_dir()`）。
3. **替换策略（`ReplacePolicy`）**：
   - `NoClobber`：仅允许写入空位或已指向当前源的链接。
   - `Recorded { mode }`：仅允许覆盖与历史记录模式一致的对象（例如 `symlink` 记录不能删掉用户改成的真实目录）。
   - `UserConfirmed`：仅在用户显式确认（如 adopt、`--force`、覆盖更新）时替换既有目录。
4. **共享目录引用检查**：多个工具可能共享同一路径（如 `~/.config/agents/skills` 或项目下 `.agents/skills`）。移除或禁用某工具时，先通过 `ownership_key` 检查是否仍有其他活跃工具引用同一规范路径，存在引用时仅删 DB 记录而不删磁盘文件。

## 4. Git 传输、凭据与备份/合并流

- **统一系统 `git` 传输与路径发现（`git_command.rs`, `git_backup.rs`, `git_fetcher.rs`）**：
  - 所有联网 Git 操作（备份 `fetch`/`push`/`ls-remote`/`clone` 与技能仓库 `ls-remote`/`clone`/`fetch`）均统一通过系统 `git` CLI 执行，优先查找 `PATH` 中的可执行文件，GUI 进程未继承完整 `PATH` 时按平台回退常见安装目录（Windows: `ProgramFiles\Git\cmd\git.exe`、`ProgramFiles(x86)\Git\cmd\git.exe`、`LOCALAPPDATA\Programs\Git\cmd\git.exe`；macOS/Linux: `/opt/homebrew/bin/git`、`/usr/local/bin/git`、`/usr/bin/git`）。
  - 备份与拉取子进程均设置 `GIT_TERMINAL_PROMPT=0`、通过 `-c http.proxy=... -c https.proxy=...` 同步应用 `proxy_url` 配置、遵循 `NETWORK_TIMEOUT` / `run_git_watched`（300s）超时控制，并保留系统 `git` 原文 `stderr` 供 `AppError::classify_git_error` 与前端错误映射使用。
- **凭据注入（`git_credentials.rs`）**：
  - 备份远端 HTTPS 凭据保存在 OS Keychain（`keyring` 服务名 `skills-master-git-backup`）中，运行系统 `git` 时通过 `GIT_ASKPASS`（`<base_dir>/git-askpass.sh`）与 `SKILLS_MASTER_ASKPASS_*` 环境变量动态注入，不写入 `.git/config` 或 SQLite；技能源安装与更新检查复用系统 `git` 自身的凭据助手（如 GCM、`osxkeychain`、`libsecret`、`gh auth setup-git`）及 SSH 配置。
- **纯本地 `git2` 能力边界（`git2` `default-features = false`）**：
  - `git2` 仅编译纯本地核心能力，不承担任何 HTTP/SSH 网络传输；仅用于对象级三方合并（`core/merge/`）、`unchanged_subtrees` / `get_head_revision` / `checkout_revision` / 本地缓存检出回退（`git_fetcher.rs`，其中 `relative_subpath` 统一输出跨平台 `/` 分隔符）与 `upstream_absence_is_certain`（`commands/skills.rs`）的本地树对象读写。
- **文件监听静音窗口（`file_watcher.rs`）**：应用自身执行同步/写操作时会激活 `SELF_WRITE_MUTE`（1200ms）并记录写入根路径，过滤自身回声事件；若窗口期内命中其他路径改动则延迟至窗口结束后触发 `app-files-changed`。
- **自动备份（`auto_backup.rs`）**：中央仓库非 `.git` 变更触发 120s 防抖，失败采用指数退避（最大 `2^5 * 2min`）；退出应用时调用 `commit_on_exit` 做快速本地提交。
- **对象级三方合并（`core/merge/`）**：默认启用（`merge_engine != "system"`），按 Skill 对象而非文本行做三方合并；遇到真正冲突时保留本地版本并记录到待处理冲突，等待用户在 Backup 页面选择处理策略。

## 5. 更新保护（`held_back_removals`）

- Git/本地更新会整体替换技能目录；若检测到新版本缺少旧目录中已有的文件，则中止替换并上报受保护文件路径（GUI 弹窗确认，CLI 拒绝自动覆写），防止用户本地附加文件被静默删除。
