# Fork 演进与决策日志（ADR）

本文件记录从上游 `xingkongliang/skills-manager`（`v1.45.0` 基线）分叉后，本 Fork 的维护约定、痛点分析与所有架构/行为改造决策。

---

## [Fork-001] 2026-12-03 — 纳入 `AGENTS.md` 与 `codewiki/` 版本控制

- **背景**：上游仓库通过 `.gitignore` 忽略 `AGENTS.md` 与 `CLAUDE.md`，导致克隆或 Fork 后仓库中缺少维护规范与项目上下文，而 `scripts/check-ui-spec.mjs`、`scripts/check-i18n.mjs` 仍引用 `AGENTS.md` 中的规则。
- **决策**：
  1. 从 `.gitignore` 移除 `AGENTS.md`，将其纳入 Fork 版本控制。
  2. 在仓库根目录建立受版本控制的 `codewiki/` 目录（避免与 `.gitignore` 中上游私有的 `docs` 忽略规则冲突），并在 `AGENTS.md` 中强制约定每次代码/行为变更必须同步更新 `codewiki/`。
- **影响文件**：`.gitignore`、`AGENTS.md`、`codewiki/*`。

---

## [Fork-002] 2026-12-06 — 移除 `git2` `vendored-openssl` 与联网传输引擎，收敛为统一系统 Git 引擎

- **背景**：上游在 `src-tauri/Cargo.toml` 为 `git2` 开启 `features = ["vendored-openssl"]`，导致 Windows 本地构建依赖 Strawberry Perl 与 NASM（`openssl-src` 编译）；同时存在系统 `git` 与 `git2_engine` / `git2` 联网回退两套网络路径，行为与凭据来源割裂。
- **决策**：
  1. **精简 `git2` 特性**：将 `src-tauri/Cargo.toml` 中 `git2` 改为 `default-features = false`，移除 libgit2 的 HTTPS/SSH/OpenSSL 传输栈，Windows 构建仅需 Rust + MSVC。注：`Cargo.lock` 中 `libssh2-sys` 与 `openssl-probe v0.1.6` 已移除，`openssl-src` 在全目标依赖树（`cargo tree --target all`）中已无任何调用方，但 `openssl-sys` / `openssl-probe v0.2.1` 因 Linux 目标下 `reqwest`（`native-tls`）与 `rustls-native-certs` 仍保留在 `Cargo.lock` 中（Windows 不构建）。
  2. **移除 `git2` 联网引擎与回调**：删除 `src-tauri/src/core/git2_engine.rs`、`git_credentials::install_git2_credentials` 及 `git_fetcher.rs` 中的 `git2` 远程克隆/tag 克隆/`ls-remote` 回退；保留 `git2` 纯本地能力（`core/merge/`、`commands/skills.rs::upstream_absence_is_certain`、`git_fetcher.rs` 本地树比较与缓存检出）。
  3. **统一走系统 `git` + OS 凭据注入**：
     - 备份网络操作（`git_backup.rs`、`commands/git_backup.rs`、`skills-manager-cli.rs`）全部收敛至系统 `git`，将原 `sync_engine_pref` 改为 `sync_proxy_pref`（通过 `-c http.proxy=... -c https.proxy=...` 注入 `proxy_url`），保持 `RepoLock`、300s 超时控制与 `AppError::classify_git_error`；旧 DB 中残留的 `git_backup_engine = "git2"` 设置项直接无害忽略，不做破坏性迁移。
     - `git_fetcher.rs` 系统 `git` 失败时直接透传原始 `stderr`，不吞掉错误或返回假 `Ok`。
  4. **强化 GUI 启动下的 `git` 路径发现**：`git_command.rs` 优先使用 `PATH` 中的 `git`，未命中时按平台检查常见安装位置（Windows: `ProgramFiles\Git\cmd\git.exe` / `ProgramFiles(x86)\Git\cmd\git.exe` / `LOCALAPPDATA\Programs\Git\cmd\git.exe`；macOS/Linux: `/opt/homebrew/bin/git`、`/usr/local/bin/git`、`/usr/bin/git`），同时保留 `CREATE_NO_WINDOW` 与 Linux AppImage `LD_LIBRARY_PATH` 清理。
  5. **清理设置页与多语言配置**：从 `src/views/Settings.tsx` 移除 `gitEngineGit2` 开关（保留 `gitMergeEngineObject` 对象级三方合并开关），并同步删除 5 个 `src/i18n/*.json` 中的 `settings.gitEngineGit2` / `settings.gitEngineGit2Desc`。
- **取舍与前置假设**：目标机器需安装系统 `git`（绝大多数开发环境已具备，GUI 未继承终端 `PATH` 时由 `git_command.rs` 兜底发现）；`git_credentials.rs` 的 OS Keychain + `git-askpass.sh` 负责备份远端凭据，私有技能源依赖用户系统 git 凭据助手或 SSH。
- **影响文件**：`src-tauri/Cargo.toml`、`src-tauri/Cargo.lock`、`src-tauri/src/core/mod.rs`、`src-tauri/src/core/git2_engine.rs`（删除）、`src-tauri/src/core/git_credentials.rs`、`src-tauri/src/core/git_backup.rs`、`src-tauri/src/core/git_fetcher.rs`、`src-tauri/src/core/git_command.rs`、`src-tauri/src/core/auto_backup.rs`、`src-tauri/src/commands/git_backup.rs`、`src-tauri/src/bin/skills-manager-cli.rs`、`src/views/Settings.tsx`、`src/i18n/{en,zh,zh-TW,es,ko}.json`、`AGENTS.md`、`codewiki/{modules,data-and-sync-flows,fork-decisions}.md`。
