# Headless ML CLI 开发与发布

- 在本 fork 独立迭代。
- 改动从真实 CLI 入口验证。命令用法有变，默认英文 README 和中文版一起更新。
- 面向用户的变化随提交写入 `CHANGELOG.md` 的 `Unreleased`，说明用户能做什么、升级时要留意什么。
- 日常推送只做构建和测试。发布前，用解压后的 CLI 验证 macOS、Windows、Linux 的 x64 和 ARM64 构建。
- 发布前列出拟用版本号和自上次公开 Release 以来的变化。只有维护者明确确认本次发布，才创建或重打标签、发布 GitHub Release。
- 确认后将 `Unreleased` 归入对应版本，手动运行发布工作流。标签用 `headless-cli-vX.Y.Z`，Release 正文取该版本的 changelog，并附上与上次公开版本的比较链接。
