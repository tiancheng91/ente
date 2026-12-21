# Ente Headless ML CLI

[English](README.md) · **简体中文**

如果你自建了 Ente Photos，可以把人脸检测和语义搜索索引交给家里常开的机器。Linux 服务器、能运行对应 Linux 二进制的 NAS，或闲置的 Mac mini 都可以，平时用的电脑不用一直开着。

部署只需一个可执行文件，也不用启动桌面客户端。它每次下载一张照片，在本机解密、推理，再把加密的索引写回 Ente。家里几个人各用一个账号时，开一个 daemon 就能轮流处理；每个账号单独记进度，重启后接着跑。

这是基于 Ente 源码独立维护的 fork。项目复用 Ente 官方 Rust 模型、加密和数据协议，在本仓库迭代 CLI，并以 `headless-cli-v*` 标签独立发布。[项目上游](https://github.com/ente-io/ente) · [许可证](LICENSE)

[更新记录](CHANGELOG.md)

## 安装

构建覆盖 macOS、Linux 和 Windows 的 x64 与 ARM64。下载与系统和处理器匹配的 `ente-headless-cli-<平台>-<架构>` 压缩包。macOS 和 Linux 使用 `.tar.gz`，Windows 使用 `.zip`。解压后将唯一的 `ente` 或 `ente.exe` 放入 PATH。可对照同版本的 `SHA256SUMS` 核验下载。macOS 包未经签名和公证。[CLI 下载](https://github.com/tiancheng91/ente/releases)

## 快速上手

先在 Ente Photos 设置里开启机器学习。把下面的地址换成自己的 Museum API 地址，按提示输入邮箱和密码。`personal` 是这个账号在本机的别名。

```sh
ente account login --app photos --account personal --host https://api.example.org
```

登录成功后，运行第二条命令启动索引。

```sh
ente photos ml daemon --account personal
```

首次运行会下载模型。保持终端打开即可每小时检查新照片；按 Ctrl+C 停止。

### 常用命令

| 想做什么 | 命令 |
| --- | --- |
| 只查本地进度 | `ente photos ml status --account personal` |
| 预估待处理数（会查询远端） | `ente photos ml index --account personal --dry-run` |
| 只处理 10 张 | `ente photos ml index --account personal --limit 10` |
| 只处理指定相册 | `ente photos ml index --account personal --album "Trips"` |
| 全量复查远端索引 | `ente photos ml index --account personal --rescan` |
| 指定登录邮箱 | `ente account login --app photos --account personal --email alice@example.org --host https://api.example.org` |
| 从凭据文件登录 | `ente account login --app photos --account personal --host https://api.example.org --input credentials.json --no-input` |
| 以 JSON 查看本地进度 | `ente photos ml status --account personal --offline --json` |
| 添加第二个账号 | `ente account login --app photos --account family --host https://api.example.org` |
| 列出本机账号 | `ente account list` |

添加账号时选一个未用过的别名。省略 `--account` 会尝试重新登录当前选中的账号。

### 常驻运行（可选）

| 想做什么 | 命令 |
| --- | --- |
| 单个账号 | `ente photos ml daemon --account personal` |
| 指定多个账号 | `ente photos ml daemon --accounts personal family` |
| 所有已登录的 Photos 账号 | `ente photos ml daemon --all-account` |
| 每半小时检查一个相册 | `ente photos ml daemon --account personal --album "Trips" --poll-seconds 1800` |

启动后立即运行，之后默认每小时一次。账号依次处理，上轮还在跑时跳过本次调度。某个账号关闭机器学习时会跳过该账号，保留本地核验进度；重新开启后，下轮自动继续。

扫描时可以运行 `ente photos ml status --account personal` 查看进度。每张照片的索引上传并在本地保存成功后，`verified` 就会更新。

不支持的图片会按账号记在本地，计入 `ml status` 的 `failed`。后续扫描自动跳过。升级解码器后可用 `ml index --rescan` 重试，该命令会复查整个选定范围。

### 先用本地照片试跑

```sh
ente photos ml analyze-local "/path/to/photo.jpg"
```

这条命令无需账号。首次推理时，CLI 会从 `models.ente.com` 下载并校验 Face 和 CLIP 模型，存入系统缓存目录（macOS 下是 `~/Library/Caches/ente/headless-ml/`）。之后可以用 `--offline` 处理本地照片。输出中的 `face_count` 是检测到的人脸数，`clip_dimensions` 是图像向量维度，`used_coreml` 表示本次推理是否使用了 CoreML。

## 在 macOS 上自动索引

直接运行安装脚本，LaunchAgent 会依次处理本机所有已登录的 Photos 账号。手动运行和 LaunchAgent 都优先使用 `ENTE_CLI_VAULT_KEY`，未设置时读取 `~/.config/ente-cli/vault-key`，文件不存在时使用系统密钥存储。已有密钥文件建议设为仅本人可读写（`chmod 600`）。已有账号的数据目录继续沿用。

安装好 Release 中的 CLI 并登录后，用同一用户运行：

```sh
curl -fsSLo install-headless-launchagent.sh https://raw.githubusercontent.com/tiancheng91/ente/2932867edcefc3df3e49264925ba99a32c6185b8/rust/scripts/install-headless-launchagent.sh && bash install-headless-launchagent.sh
```

查看服务状态：

```sh
launchctl print "gui/$(id -u)/net.appsvc.ente-headless-ml"
```

看到 `state = running` 和 `pid` 表示进程已启动。若提示 `Could not find service`，当前用户会话还没有加载这个任务。若进程反复退出，查看 `last exit code`；非零值表示上一次运行出错。需要看 CLI 的具体报错时，在终端运行 `ente photos ml daemon --all-account`。

卸载任务：

```sh
launchctl bootout "gui/$(id -u)/net.appsvc.ente-headless-ml"
rm "$HOME/Library/LaunchAgents/net.appsvc.ente-headless-ml.plist"
```

## 在 Linux 上自动索引

用登录 Ente 的 Linux 用户运行同一份脚本。脚本通过 systemd 用户服务立即启动 daemon，并设置登录自启。服务器需要退出登录后继续运行时，可为该用户执行 `loginctl enable-linger "$USER"`。

安装好 Release 中的 CLI 并登录后，用同一用户运行：

```sh
curl -fsSLo install-headless-launchagent.sh https://raw.githubusercontent.com/tiancheng91/ente/2932867edcefc3df3e49264925ba99a32c6185b8/rust/scripts/install-headless-launchagent.sh && bash install-headless-launchagent.sh
```

查看服务状态：

```sh
systemctl --user status ente-headless-ml.service
journalctl --user -u ente-headless-ml.service -f
```

## 构建与发布

在 `rust/` 下执行 `cargo build --locked --release -p ente-cli --features headless-ml`。从源码运行时需要设置 `ENTE_ONNXRUNTIME_LIBRARY`，指向兼容的动态库。发行版将 ONNX Runtime 嵌入二进制，在开始推理时通过私有临时文件加载。[源码运行说明](docs/docs/cli/photos.md#analyze-a-local-image-on-apple-silicon)

GitHub Actions 在 macOS ARM64 上构建 CLI，解压成品包并验证离线 CoreML 推理。推送新的 `headless-cli-vX.Y.Z` 标签后，验证通过的压缩包和 SHA-256 校验文件会发布到本仓库的 Releases。[发布工作流](.github/workflows/headless-ml-poc.yml)
