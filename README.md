<h1 align="center">⚠️ AI-GENERATED PERSONAL FORK ⚠️</h1>
<h1 align="center">⚠️ 本 Fork 改造代码与文档主要由 AI 生成 ⚠️</h1>

<p align="center">
  <strong>PERSONAL USE ONLY · 个人自用 Fork · NO OFFICIAL SUPPORT · 请勿直接作为生产发行版使用</strong>
</p>

> [!CAUTION]
> **AI 生成声明 / AI-Generated Notice**
>
> **中文：** 本仓库是基于上游项目的个人定制 Fork，其中的功能改造、重构脚本、文档（含 `codewiki/`）与提交内容**主要由 AI（大语言模型编程助手）生成或辅助完成**。代码可能未经过跨平台（macOS / Linux）完整真机实测，仅在作者个人环境中按需使用。
>
> **English:** This repository is a personal custom fork of the upstream project. Its modifications, refactorings, and documentation (including `codewiki/`) are **primarily generated or assisted by AI coding agents**. Changes may not be exhaustively verified across all platforms (e.g., macOS / Linux) and are tailored strictly for the fork owner's personal environment.

---

# 🛑 免责声明 / Disclaimer

> [!IMPORTANT]
> **本 Fork（Skills Master）的应用更新与发布包均来自本仓库：** [https://github.com/Pathto1804/skills-master/releases](https://github.com/Pathto1804/skills-master/releases)
>
> **如需原版 `Skills Manager` 官方版本、文档或支持，请前往上游原仓库：** [https://github.com/xingkongliang/skills-manager](https://github.com/xingkongliang/skills-manager)

## 中文声明

1. **个人自用性质**：本仓库仅作为作者个人自用 Fork（应用已更名为 **Skills Master**，包名 `skills-master`，支持与原版 `Skills Manager` 共存），用于实验和保留个人特定工作流所需的修改（例如：移除 `git2` 的 `vendored-openssl` 编译依赖与联网引擎、统一通过系统 `git` + OS 凭据库同步、与上游进程/数据彻底隔离等）。
2. **不提供维护与支持**：本 Fork **不承诺**长期维护、向后兼容、安全更新或响应任何 Issue / Pull Request；分支历史、代码结构及配置可能随时因个人需要而调整。
3. **风险自负**：本仓库依据根目录 [LICENSE](./LICENSE) 按“原样（AS IS）”提供，不对任何适用性、稳定性或数据安全作担保。任何因使用本 Fork 导致的损失由使用者自行承担。
4. **更新与发行来源**：**Skills Master** 的应用检查更新与安装包发布均指向本仓库 [Pathto1804/skills-master/releases](https://github.com/Pathto1804/skills-master/releases)；常规原版用户仍请前往上游仓库 [xingkongliang/skills-manager](https://github.com/xingkongliang/skills-manager) 获取正式版本与完整文档。

## English Disclaimer

1. **Personal Fork Only**: This fork (rebranded as **Skills Master** / `skills-master` for side-by-side coexistence with upstream `Skills Manager`) is maintained strictly for the owner's personal use and workflow adjustments (such as stripping `vendored-openssl` / `git2` network transport in favor of system `git` and OS credential helpers).
2. **No Support or Warranty**: This fork offers **no guarantee** of maintenance, backwards compatibility, stability, or response to issues/PRs. Branches and implementations may change at any time without notice.
3. **Use at Your Own Risk**: Provided "AS IS" without warranty of any kind under the root [LICENSE](./LICENSE). You assume all risks if you choose to build or run code from this fork.
4. **Releases & Updates**: **Skills Master** in-app update checks and releases are served from this repository ([Pathto1804/skills-master/releases](https://github.com/Pathto1804/skills-master/releases)). If you want the original upstream `Skills Manager` official releases, documentation, or support, please visit [xingkongliang/skills-manager](https://github.com/xingkongliang/skills-manager).

---

## Fork 记录索引 / Fork Notes

- 工程架构与 Fork 变更决策记录：[`AGENTS.md`](./AGENTS.md) · [`codewiki/README.md`](./codewiki/README.md) · [`codewiki/fork-decisions.md`](./codewiki/fork-decisions.md)
- 原始许可协议 / License：[`LICENSE`](./LICENSE)
