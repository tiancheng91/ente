# Ente Headless ML CLI

[English](README.md) · **简体中文**

如果你自建了 Ente Photos，可以把人脸检测和语义搜索索引交给家里常开的机器。Linux 服务器、能运行对应 Linux 二进制的 NAS，或闲置的 Mac mini 都可以，平时用的电脑不用一直开着。

部署只需一个可执行文件，也不用启动桌面客户端。它每次下载一张照片，在本机解密、推理，再把加密的索引写回 Ente。家里几个人各用一个账号时，开一个 daemon 就能轮流处理；每个账号单独记进度，重启后接着跑。

这是基于 Ente 源码独立维护的 fork。项目复用 Ente 官方 Rust 模型、加密和数据协议，在本仓库迭代 CLI，并以 `headless-cli-v*` 标签独立发布。[项目上游](https://github.com/ente-io/ente) · [许可证](LICENSE)

[更新记录](CHANGELOG.md)

## 安装

构建覆盖 macOS、Linux 和 Windows 的 x64 与 ARM64。下载与系统和处理器匹配的 `ente-headless-cli-<平台>-<架构>` 压缩包。macOS 和 Linux 使用 `.tar.gz`，Windows 使用 `.zip`。解压后将唯一的 `ente` 或 `ente.exe` 放入 PATH。可对照同版本的 `SHA256SUMS` 核验下载。macOS 包未经签名和公证。[CLI 下载](https://github.com/tiancheng91/ente/releases)

### 先用本地照片试跑

```sh
ente photos ml analyze-local "/path/to/photo.jpg"
```

这条命令无需账号。首次推理时，CLI 会从 `models.ente.com` 下载并校验 Face 和 CLIP 模型，存入系统缓存目录（macOS 下是 `~/Library/Caches/ente/headless-ml/`）。之后可以用 `--offline` 处理本地照片。输出中的 `face_count` 是检测到的人脸数，`clip_dimensions` 是图像向量维度，`used_coreml` 表示本次推理是否使用了 CoreML。

### 为自建 Ente 图库生成索引

先在 Ente Photos 设置中为要处理的账号启用机器学习。`--host` 填自建 Ente 的 Museum API 地址，`--email` 填登录邮箱。`personal` 是自己取的本地别名。密码按提示输入。

```sh
ente account login --app photos --host https://api.example.org --account personal --email alice@example.org
ente photos ml index --account personal --limit 10 --dry-run
ente photos ml index --account personal --limit 10
```

如果同一台机器还要处理第二个账号，登录时给它一个未使用的别名，例如 `family`。

```sh
ente account login --app photos --host https://api.example.org --account family --email bob@example.org
ente account list
```

本机已有选中账号时，省略 `--account` 会尝试重新登录该账号。此时输入另一个用户的邮箱，就可能遇到 `authenticated identity does not match the saved account`。

- index 和 daemon 按账号记住已核验的图片，重启后继续使用。服务端报告索引变更时会重新检查该文件。使用 `index --rescan` 全量复查远端索引，可加 `--dry-run` 只统计缺失项。完整索引会保留。`cached` 是 `skipped` 中通过本地记录跳过的数量。
- 运行 `ente photos ml status --account personal` 可查看本地图库的可处理图片总数、已核验数和未核验数。查询只读本地数据库，无需访问服务端或对象存储。
- `--dry-run` 查询远端索引并统计待处理图片，跳过原图下载和索引上传。
- `--limit` 限制本次需要处理的图片数。省略 `--album` 会扫描账号拥有的图片。
- 已有完整索引的图片会被跳过。只缺 Face 或 CLIP 时，CLI 补算缺失部分，合并后上传。
- 原图解密到临时文件，处理后清理。当前按顺序执行；中断后重新运行同一命令即可继续。

## 在 macOS 上自动索引

前台运行 `ente photos ml daemon --account personal`。指定多个账号用 `--accounts personal family`，全部已登录的 Photos 账号用 `--all-account`。启动后立即执行首轮，账号依次处理。默认每小时触发一次，上一轮仍在执行时跳过该次触发。可用 `--poll-seconds` 调整周期。

直接运行安装脚本，LaunchAgent 会依次处理本机所有已登录的 Photos 账号。脚本也接受一个或多个账号名，也支持 `--all-account`。手动运行和 LaunchAgent 都优先使用 `ENTE_CLI_VAULT_KEY`，未设置时读取 `~/.config/ente-cli/vault-key`，文件不存在时使用系统密钥存储。已有密钥文件建议设为仅本人可读写（`chmod 600`）。已有账号的数据目录继续沿用。

```sh
bash install-headless-launchagent.sh
launchctl print "gui/$(id -u)/net.appsvc.ente-headless-ml"
tail -F "$HOME/Library/Logs/ente-headless-ml/progress.log"
tail -n 5 "$HOME/Library/Logs/ente-headless-ml/results.log"
```

卸载任务：

```sh
launchctl bootout "gui/$(id -u)/net.appsvc.ente-headless-ml"
rm "$HOME/Library/LaunchAgents/net.appsvc.ente-headless-ml.plist"
```

## 构建与发布

在 `rust/` 下执行 `cargo build --locked --release -p ente-cli --features headless-ml`。从源码运行时需要设置 `ENTE_ONNXRUNTIME_LIBRARY`，指向兼容的动态库。发行版将 ONNX Runtime 嵌入二进制，在开始推理时通过私有临时文件加载。[源码运行说明](docs/docs/cli/photos.md#analyze-a-local-image-on-apple-silicon)

GitHub Actions 在 macOS ARM64 上构建 CLI，解压成品包并验证离线 CoreML 推理。推送新的 `headless-cli-vX.Y.Z` 标签后，验证通过的压缩包和 SHA-256 校验文件会发布到本仓库的 Releases。[发布工作流](.github/workflows/headless-ml-poc.yml)
