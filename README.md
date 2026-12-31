<p align="center">
  <img src="assets/icons/128x128.png" alt="折页 P 图标" width="88">
</p>

# PasterToolsForDesktop

一款常驻托盘的桌面剪贴板工具。按下 **Ctrl + Shift + V**，输入几个关键词，选中一条记录，按 **Enter** 就能粘贴回刚才的应用。macOS 使用 **⌘ + Shift + V**。

[下载稳定版](https://github.com/huangsheng6668/PasterToolsForDesktop/releases/latest) · [1.0.3 发行说明](docs/releases/v1.0.3.md) · [反馈问题](https://github.com/huangsheng6668/PasterToolsForDesktop/issues) · [开发指南](AGENTS.md)

![PasterToolsForDesktop 主面板。左侧按类型筛选，中间浏览卡片，右侧预览选中的内容](design-system/ipaste/previews/wide.png)

## 安装与首次使用

从 [Releases](https://github.com/huangsheng6668/PasterToolsForDesktop/releases) 选择系统对应的文件。文件名中的星号代表版本号。

| 平台 | 安装文件 | 安装方法 |
| --- | --- | --- |
| Windows x64 | `PasterToolsForDesktop_*_x64-setup.exe` | 运行安装器，完成后从开始菜单启动 |
| macOS Apple Silicon | `PasterToolsForDesktop_*_aarch64.dmg` | 将应用拖入“应用程序” |
| macOS Intel | `PasterToolsForDesktop_*_x64.dmg` | 将应用拖入“应用程序” |

启动后可从系统托盘或菜单栏打开主面板。macOS 自动回贴需要在“系统设置 → 隐私与安全性 → 辅助功能”授权。应用内更新签名用于校验下载内容，与 Windows 代码签名和 Apple 公证是不同的机制。

**从 iPaste 切换**　请先退出旧程序，关闭其自动启动，以免两个程序争用全局快捷键。PasterToolsForDesktop 使用独立的安装位置、数据库、系统凭据和更新通道。首次启动不会读取或删除旧程序的历史，也不会继承旧设备的配对。请保留旧数据备份，按需重新配置同步和 OCR。

## 面板里可以做什么

- **浏览与预览**　文字、网址、代码片段、颜色和图片有各自的卡片。选中卡片时，右侧预览会跟随变化。需要更多空间时可以收起预览，或打开独立查看窗口。
- **保存常用内容**　把常用回复、命令或素材存入分类。[分类名称旁显示已保存的条目总数](design-system/ipaste/previews/category.png)，打开分类后可按文本或图片筛选。清理历史不会删除分类中的快照。
- **添加备注**　选中条目后点「[备注](design-system/ipaste/previews/note.png)」，输入最多 80 个字符，按 Enter 保存，Esc 取消。清空后保存即可移除备注。历史记录和分类副本可以分别命名，支持按备注搜索，复制和粘贴仍使用原文。
- **识别图片**　在 Windows 上按 **Ctrl + Shift + O**，截图浮层出现后直接拖选，按 **Esc** 可取消。可按需安装本地模型。选择云端识别时，图片会发往你配置的服务。
- **发送到其他设备**　先核对配对信息，再向已配对的设备发送内容。也可以配置自己的云同步服务，同步支持的分类内容。

| 操作 | Windows | macOS |
| --- | --- | --- |
| 唤起主面板 | Ctrl + Shift + V | ⌘ + Shift + V |
| 选择条目（搜索框为空时也可用） | ← ↑ ↓ → | ← ↑ ↓ → |
| 切换全部、文本、图片 | Ctrl + G | ⌘ + G |
| 切换卡片与列表 | Ctrl + B | ⌘ + B |
| 显示或收起预览窗格 | Ctrl + I | ⌘ + I |
| 切换窗口布局 | Ctrl + L | ⌘ + L |
| 打开选中记录的独立预览 | 空格 | 空格 |
| 编辑选中记录的备注 | F2 | F2 |
| 粘贴到上一个应用 | Enter | Return |
| 截图识别 | Ctrl + Shift + O | 暂未开放 |

表中为默认快捷键。编辑搜索词时，左右键移动光标，上下键仍可选择条目。输入框获得焦点后，空格用于输入文字。窗口过窄时会自动隐藏侧边预览，独立预览仍然可用。

## 数据与隐私

历史记录默认保留 30 天。复制密码、访问令牌等敏感内容前，可在面板或托盘暂停捕获。历史记录保存在本机 SQLite 数据库中，图片单独存放。请妥善保护数据目录和备份。

| 系统 | 正式版数据目录 |
| --- | --- |
| Windows | `%APPDATA%\com.huangsheng6668.pastertoolsfordesktop` |
| macOS | `~/Library/Application Support/com.huangsheng6668.pastertoolsfordesktop` |

提交问题时，请使用演示数据复现。不要附上真实剪贴板、数据库、凭据、配对码或签名私钥。

## 从源码运行

使用 Rust 1.95.0、Node.js 22 或更高版本和 npm。Windows 需要 MSVC C++ 构建工具、Windows SDK 与 LLVM，macOS 需要 Xcode 命令行工具。主界面使用 Rust + GPUI，无需运行前端服务器。

```sh
git clone https://github.com/huangsheng6668/PasterToolsForDesktop.git
cd PasterToolsForDesktop
npm ci
npm run preview -- --layout side
```

预览模式使用独立数据，禁用真实剪贴板监听、全局热键和托盘。只需要运行界面时也可以直接用 Cargo。

```sh
cargo run --locked -p ipaste-gpui --bin PasterToolsForDesktop -- --preview --seed-demo --layout side
```

`npm run build` 编译主程序，`npm run build:mocr-engine` 单独编译受支持平台的 OCR 辅助程序。测试命令、目录职责和发版步骤见 [AGENTS.md](AGENTS.md)。

## 来源与许可

本项目基于 [iPaste](https://github.com/iPaste-app/iPaste) 和 [huangsheng6668/iPaste](https://github.com/huangsheng6668/iPaste) 的开发成果，独立维护原生桌面界面、安装包和更新通道。部分内部 Rust 包沿用原有名称。Windows 本地 OCR 内置模型清单，按需从 [rust-paddle-ocr](https://github.com/zibo-chen/rust-paddle-ocr/tree/2d0a7e582b955cc6627091765560a78776bcce5c/models) 的固定提交下载，并校验文件大小和 SHA-256。

按 [Apache License 2.0](LICENSE) 分发。原作者与修改说明见 [NOTICE](NOTICE)。
