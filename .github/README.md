# Codex CxLine

基于 [OpenAI Codex CLI](https://github.com/openai/codex) 的个人维护版，面向 **WSL / Linux x86_64 GNU**。在终端里用 `/cxline` 自定义状态栏，也可以随时切回官方状态栏。

[下载发布包](https://github.com/white795/codex/releases/latest) · [维护与升级记录](../docs/cxline_docs/) · [上游 README](../README.md)

## 日常使用

| 功能 | 使用方式 |
| --- | --- |
| 状态栏 | 显示模型 ID、推理强度、Fast、工作目录、Git、上下文和可用的额度信息。 |
| 个性化 | 在 `/cxline` 中选择 9 套内置主题，调整各段的显示、颜色和图标。 |
| 输入框 | 透明背景和上下边线，保留 Max、Ultra 等模式的提示符。 |
| 空闲动效 | 输入框空闲时显示 Astra 星空、Sol 日冕、Terra 草甸或 Luna 月潮。按模型和推理强度自动调整。 |
| Shell 模式 | 输入 `!` 后边线变红，底部只保留 `! for shell mode` 提示。退出后恢复状态栏。 |

首次运行沿用官方状态栏。打开 `/cxline`，确认顶部开关已开启，按 **S** 保存，再按 **Esc** 返回。按 **T** 可以切换开关，保存并返回后立即生效。

从 `0.180.0+cxline.2` 起，在 `/cxline` 按 **A** 可以循环切换输入框动效，按 **S** 保存，按 **Esc** 返回。

- **Adaptive** 是启用 CxLine 后的默认选项。新会话和恢复的会话都能播放，输入时暂停，清空后恢复。推理强度为 `none` 或模型未匹配时保持静止。
- **Official** 沿用官方 Astra 新会话的短暂星光。
- **Off** 关闭这些空闲动效。

动效遵循 `/config` 的动画和星光开关，需要终端支持真彩色并提供背景色。关闭 CxLine 会恢复官方动效和 `/statusline` 中的选择，保留已保存的主题、分段和动效设置。输入框边线和 Shell 样式保持不变。配置默认保存在 `~/.codex/cxline/config.toml`，指定 `CODEX_HOME` 时使用该目录下的 `cxline/config.toml`。

## 下载与试用

从[同一个 Release](https://github.com/white795/codex/releases/latest) 下载完整包 `codex-cxline-x86_64-unknown-linux-gnu.tar.gz` 和 `SHA256SUMS`。在下载目录执行以下命令，校验后解压到临时目录并查看版本。

```bash
(
  set -e
  archive=codex-cxline-x86_64-unknown-linux-gnu.tar.gz
  grep -F "  $archive" SHA256SUMS | sha256sum --check -
  trial=$(mktemp -d)
  tar -xzf "$archive" -C "$trial"
  mkdir "$trial/home"
  CODEX_HOME="$trial/home" "$trial/bin/codex" --version
  printf '试用目录 %s\n' "$trial"
)
```

完整包包含 `bin/`、`codex-path/`、`codex-resources/` 和 `codex-package.json`。长期使用时请保留整套目录，方便 `/daemon` 使用当前构建。单文件下载缺少配套工具。版本目录、`current` 软链接和回滚步骤见[安装说明](../docs/cxline_docs/CXLINE_MAINTENANCE.md#personal-installation-and-rollback)。

## 版本与来源

`main` 跟踪上游。每次升级从官方稳定标签 `rust-vX.Y.Z` 建立 `cxline/X.Y.Z` 分支，分支 CI 通过后按 `cxline-vX.Y.Z.N` 发布。运行 `codex-cxline --version` 可查看形如 `X.Y.Z+cxline.N` 的构建版本。

CxLine 源自 [Haleclipse/codex 的 Cometix 版本](https://github.com/Haleclipse/codex/tree/rust-v0.144.3-cometix)，原实现参考了 CCometixLine 的设计。参见 [Apache-2.0 许可证](../LICENSE) 和 [NOTICE](../NOTICE)。
