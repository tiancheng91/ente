# Ente Headless ML CLI

[English](README.md) · **简体中文**

用一台 Apple Silicon Mac 为 Ente Photos 图库生成**人脸和语义搜索索引**。CLI 从你的 Ente 服务下载并解密照片，在 Mac 上调用 CoreML 推理，再通过 Ente 的加密协议写回索引。整个过程可以在终端完成，无需启动 Ente Desktop。

这是基于 Ente 源码独立维护的 fork。项目复用 Ente 官方 Rust 模型、加密和数据协议，在本仓库迭代 CLI，并以 `headless-cli-v*` 标签独立发布。[项目上游](https://github.com/ente-io/ente) · [许可证](LICENSE)

## 在 Apple Silicon Mac 上运行

从 Release 页面下载 `ente-headless-cli-macos-arm64.tar.gz` 、`LICENSES.txt` 和同一版本的 `SHA256SUMS`，放入同一目录。解压后只有一个可执行文件 `ente`，可以单独移到 PATH 中。当前发行包未经 Apple 签名和公证。[下载 CLI](https://github.com/tiancheng91/ente/releases)

```sh
shasum -a 256 -c SHA256SUMS
tar -xzf ente-headless-cli-macos-arm64.tar.gz
./ente --version
```

### 先用本地照片试跑

```sh
./ente photos ml analyze-local "/path/to/photo.jpg"
```

这条命令无需账号。首次推理时，CLI 会从 `models.ente.com` 下载并校验 Face 和 CLIP 模型，缓存在 `~/Library/Caches/ente/headless-ml/`。之后可以用 `--offline` 处理本地照片。输出中的 `face_count` 是检测到的人脸数，`clip_dimensions` 是图像向量维度，`used_coreml` 表示本次推理是否使用了 CoreML。

### 为自建 Ente 图库生成索引

先在 Ente Photos 设置中为账号启用机器学习。把下面的服务地址和相册名换成自己的值，再登录、预览和执行。

```sh
./ente account login --app photos --host https://api.example.org
./ente photos ml index --album "Family" --limit 10 --dry-run
./ente photos ml index --album "Family" --limit 10
```

- index 和 daemon 按账号记住已核验的图片，重启后继续使用。服务端报告索引变更时会重新检查该文件。使用 `index --rescan` 全量复查远端索引，可加 `--dry-run` 只统计缺失项。完整索引会保留。`cached` 是 `skipped` 中通过本地记录跳过的数量。
- 运行 `ente photos ml status --account YOUR_ACCOUNT` 可查看本地图库的可处理图片总数、已核验数和未核验数。查询只读本地数据库，无需访问服务端或对象存储。
- `--dry-run` 查询远端索引并统计待处理图片，跳过原图下载和索引上传。
- `--limit` 限制本次需要处理的图片数。省略 `--album` 会扫描账号拥有的图片。
- 已有完整索引的图片会被跳过。只缺 Face 或 CLIP 时，CLI 补算缺失部分，合并后上传。
- 原图解密到临时文件，处理后清理。当前按顺序执行；中断后重新运行同一命令即可继续。

## 在 macOS 上自动索引

前台运行 `ente photos ml daemon --account NAME`。指定多个账号用 `--accounts NAME1 NAME2`，全部已登录的 Photos 账号用 `--all-account`。启动后立即执行首轮，账号依次处理。默认每小时触发一次，上一轮仍在执行时跳过该次触发。可用 `--poll-seconds` 调整周期。

LaunchAgent 安装脚本接受一个或多个账号名，也支持 `--all-account`。手动运行和 LaunchAgent 都优先使用 `ENTE_CLI_VAULT_KEY`，未设置时读取 `~/.config/ente-cli/vault-key`，文件不存在时使用系统密钥存储。已有密钥文件建议设为仅本人可读写（`chmod 600`）。已有账号的数据目录继续沿用。

```sh
bash install-headless-launchagent.sh YOUR_ACCOUNT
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
