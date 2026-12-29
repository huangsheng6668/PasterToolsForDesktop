# PasterToolsForDesktop 开发指南

本文件适用于整个工作区。目标仓库为 [huangsheng6668/PasterToolsForDesktop](https://github.com/huangsheng6668/PasterToolsForDesktop)，默认分支为 `main`。桌面产品、进程、快捷方式、安装包和 macOS 应用包均使用 PasterToolsForDesktop。

## 先找到改动位置

| 路径 | 职责 |
| --- | --- |
| `apps/ipaste-gpui` | 原生桌面入口、窗口、键盘、视图、后台服务与更新交接 |
| `crates/ipaste-core` | SQLite、图片目录、历史、分类快照与设置 |
| `crates/ipaste-platform` | 剪贴板、热键、托盘、自启动、系统凭据和单实例锁 |
| `crates/ipaste-sync` | 设备配对、传输和云同步 |
| `crates/ipaste-ocr`、`apps/mocr-engine` | 图片识别、模型安装和独立 ONNX 进程 |
| `crates/ipaste-updater` | 更新清单、下载白名单、签名验证和版本检查 |
| `assets/icons`、[设计说明](design-system/ipaste/MASTER.md) | 图标、界面规则和演示截图 |
| `scripts`、`.github/workflows` | 版本对齐、安装器、CI、签名与发布 |

内部包名与部分协议保留 `ipaste` 前缀。保持现有导入和协议兼容。产品的正式标识为 `com.huangsheng6668.pastertoolsfordesktop`，预览标识追加 `.preview`。切勿复用旧产品的安装目录、自动启动项、系统凭据、更新公钥或更新地址。保留 LICENSE 和 NOTICE 中的来源与署名。

## 安全运行

使用 Rust 1.95.0 和 Node.js 22 以上版本。Windows 需要 MSVC、Windows SDK、LLVM，制作安装包需要 NSIS。依赖版本以 Cargo.lock 和 package-lock.json 为准。

```sh
npm ci
npm run preview -- --layout side
npm run preview -- --window settings
```

- 默认使用 `--preview --seed-demo`，自动化测试使用新建的临时 `--data-dir` 和内存凭据。直接启动正式版会连接真实剪贴板、系统热键和用户数据库。
- 界面改动检查浅色、深色、窄窗、宽窗和高 DPI。保留卡片与列表切换、联动预览和独立查看窗口。测试中文输入法组合态、键盘焦点、滚动定位与关闭后恢复。
- 耗时的数据库操作、网络访问、图片解码和 OCR 放到后台。GPUI 更新只消费当前窗口和当前选择有效的结果。主程序的正常依赖图中不引入 WebView 或 ONNX Runtime。
- 数据变更需覆盖历史库升级、失败回滚和锁冲突。不要清理真实用户数据来修复测试。截图、日志和测试样本不得包含个人剪贴板、凭据、配对内容或私钥。
- 多工作区构建时检查 `CARGO_TARGET_DIR`，同一机器上的相同工具链可复用缓存。避免并发运行会覆盖同名产物的构建。不要把 target、node_modules 或模型目录提交到仓库。

## 验证改动

在仓库根目录执行相关检查。发布前运行全部命令，并说明未执行的平台和跳过的测试。

```sh
cargo fmt --all -- --check
cargo check --locked --workspace --all-targets
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
npm run lint
npm run test:scripts
npm run build
npm run build:mocr-engine
```

`npm run build` 只构建主程序。辅助进程在 Windows x64 和 macOS Apple Silicon 上构建。Node 工具用于维护、测试和签名，桌面运行时由 Rust 和 GPUI 提供。

## 发布

1. 核对 Git 远端和分支。运行 `npm run release` 输入版本，检查所有清单和锁文件。编写 `docs/releases/vX.Y.Z.md`，使用隔离数据更新截图。
2. 在线签名时配置仓库 Actions 密钥 `TAURI_SIGNING_PRIVATE_KEY`，有密码时同时配置 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`。推送匹配的 `vX.Y.Z` 标签触发稳定发布。私钥必须与 `key/updater.key.pub` 匹配，禁止输出或提交私钥。
3. 离线签名时在 main 上使用精确提交标题 `release: prepare vX.Y.Z`。Release 工作流创建草稿并上传三个 updater 构件。核对构建提交及每个文件的 SHA-256，在受信设备上解压并使用 `node scripts/sign-updater-artifact.mjs --engine tauri <文件> X.Y.Z` 逐一签名。仅为签名进程提供私钥环境变量。
4. 运行 `cargo run --locked -p ipaste-updater --example verify_release -- <构件目录>`。把三个同名的 `.sig` 文件放入 `docs/releases/vX.Y.Z/`，紧接构建提交创建标题为 `release: sign vX.Y.Z` 的提交。只提交签名文件。工作流重新下载草稿，验证公钥、版本、来源和安装包后发布。
5. 确认 Release 非草稿，Windows x64、macOS Intel 和 Apple Silicon 安装包可下载，`latest.json` 中的平台、版本、URL 和签名与实际资产一致。任意平台缺失或验签失败时保留草稿，排查后再发布。不要重写已经公开的版本标签。
