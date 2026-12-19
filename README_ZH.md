###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

# hono

适用于 Usenet 和 Nostr 的聊天客户端。Tauri 2 (Rust) + Vue 3。

*hono* — 毛利语，意为“连接、联合”。

两种传输方式，一个界面：

| 传输方式 | 群组 | 身份 |
|---|---|---|
| Usenet (NNTP) | 新闻组，从服务器目录订阅 | 服务器登录，发件人 = 电子邮件地址 |
| Nostr | 通过 `h` 标签自定义群组，群组元数据作为 kind 30000 事件 | 密钥对 (npub/nsec)，中继列表 |

同一时间只有一种传输方式处于激活状态，可在设置中切换。数据本地保存在 SQLite 中，
消息不存放在第三方服务器上。

## hono 能做什么

左侧栏的五个区域：

| 区域 | 内容 |
|---|---|
| **主页** | 个人页面：个人资料头部（可在原地编辑）、编辑框、自己的帖子及评论 |
| **联系人** | 在你的群组或私信中发过言的人；点击打开其页面，带“发送消息”按钮 |
| **消息** | 私信（NIP-04），每个对话对象一个会话 |
| **群组** | 已订阅的群组、新建群组（公开的进入目录，或私有）、目录位于“公开群组”下 |
| **设置** | 传输方式、Nostr 身份、中继、公告密钥、Usenet 服务器、屏蔽列表、外观 |

- 新群组的 ID 由显示名称加八个随机字符组成（如 `hono-welcome-k3m9p2q7`），也可以手动指定。
- 公开群组登记在目录 `hono-groups` 中；应用公告位于频道 `hono-announce`（可选按某个密钥过滤）。
- 表情回应（kind 7，每人对每条帖子一个）以及个人页面上的评论。
- 图片：在编辑框中选择，缩小到 320 像素，以约 15 KB 以下的 JPEG 嵌入帖子（`data:` URL）。
- 无依赖的 Markdown 渲染器；界面支持 de/en/fr/ru/es/zh-Hans。
- 托盘：关闭和最小化会将 hono 收进托盘，“退出”在托盘菜单中。
- 通过 GitHub 发布检查更新（左上角菜单 →“检查更新”）。

**诚实的边界：**“私有”群组只是未公开列出，并非保密——知道 ID 的人都能读取。
NIP-04 加密私信内容，但不加密元数据（谁和谁通信）。`nsec` 和 Usenet 密码目前以明文
保存在 SQLite 中，系统密钥环尚未实现。

## 技术栈

| 部分 | 技术 |
|---|---|
| 外壳 | Tauri 2，自定义圆角窗口，托盘图标 |
| 后端 | Rust：SQLite (`rusqlite`)、NNTP 客户端、Nostr (secp256k1、tokio-tungstenite) |
| 前端 | Vue 3 (Composition API)、Vite 6、Photon CSS、自研 Markdown 渲染器 |
| 语言 | 德语、英语、法语、俄语、西班牙语、简体中文 |
| 持久化 | SQLite，位于 `app_data_dir()/database/core.db`，模式 v7，支持迁移 |

## 开发

```bash
npm install
npm run tauri dev      # 带 Rust 后端的应用
npm run dev            # 仅在浏览器中运行前端（内存数据库）
```

不经 `tauri dev` 启动的调试构建会加载 `devUrl`，需要 5173 端口上的 Vite 服务器。

### 无 Usenet 访问时的测试

本地模拟服务器会响应 hono 使用的命令：

```bash
python3 internal-notes/dev/fake-nntp.py 1119
```

在设置中填写：服务器 `127.0.0.1`，端口 `1119`，加密“未加密”，用户名和密码任意。
然后在服务器目录中订阅 `alt.hono.test`。

### 离线测试 Nostr

```bash
# 内存中的本地中继
cd src-tauri
cargo run --example dev_relay -- 7777

# 准备配置（身份、中继、群组）并写入一条他人的帖子
cargo run --example seed_nostr -- /路径/core.db ws://127.0.0.1:7777
```

通过 `XDG_DATA_HOME` 让应用使用该目录，以免影响真实的数据库：

```bash
XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono
```

仅以只读方式检查公共中继（不会发布任何内容）：

```bash
cd src-tauri && cargo run --example relay_probe
```

### 测试

```bash
cd src-tauri && cargo test
node internal-notes/dev/check-locales.mjs   # 检查翻译
```

### 翻译

文本位于 `src/renderer/src/i18n/locales/`。源文件是 `de.json`；如果其他语言缺少某个
键，则显示德语文本。因此新文本总是先加入 `de.json`，再加入其余五个文件。

```bash
node internal-notes/dev/check-locales.mjs
```

报告各语言缺失或多余的键、空值、丢失的占位符（`{count}`、`{channel}` 等）以及缺失
的复数形式。

## 构建

```bash
npm run tauri build
```

### AppImage (Linux)

`npx tauri build --bundles appimage` 在某些系统上会因三个环境陷阱而失败（缺少
`mksquashfs`、继承了 `APPDIR`/`APPIMAGE` 变量、AppDir 中文件权限过严）。因此使用：

```bash
internal-notes/dev/build-appimage.sh
```

产物：`src-tauri/target/release/bundle/appimage/hono_<version>_amd64.AppImage`。
脚本会把缺少的工具下载到 `~/opt/`（无需 root）。**有意不**打包 GTK 和 WebKitGTK：
界面进程总是从系统启动 WebKit 辅助进程，因此界面和辅助程序必须来自同一个系统包——
所以目标系统需要安装 GTK 3 和 WebKitGTK 4.1。

### deb 与 rpm

```bash
npx tauri build --bundles deb,rpm
```

产物位于 `src-tauri/target/release/bundle/deb/` 和 `.../rpm/`。构建机上需要 `dpkg` 或
`rpmbuild`。

### 发布（GitHub Actions）

推送 `v*` 标签（如 `v0.4.0`）会触发 `.github/workflows/release.yml`：GitHub 构建
Windows、macOS 和 Linux 安装包，并创建草稿发布（AppImage、deb、rpm、NSIS、MSI、DMG）。
检查后发布——此后 hono 的更新检查就会报告新版本。

## 结构

```
src/renderer/          Vue 前端（Vite 根目录）
src-tauri/             Rust 后端、Tauri 配置、数据库命令
internal-notes/        工作笔记、现状清点、Usenet 参考资料
```

## 许可证

MIT，见 [LICENSE](LICENSE)。
