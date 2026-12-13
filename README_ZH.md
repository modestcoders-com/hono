###### [DE](./README.md) | [EN](./README_EN.md) | [ES](./README_ES.md) | [FR](./README_FR.md) | [RU](./README_RU.md) | [ZH](./README_ZH.md)

#hono

适用于 Usenet 和 Nostr 的聊天客户端。Tauri 2 (Rust) + Vue 3。

*hono* — 毛利语，意为“连接、联合”。

两种传输方式，一个界面：

| 传输方式 | 群组 | 身份 |

|---|---|---|

| Usenet (NNTP) | 新闻组，从服务器目录订阅 | 服务器登录，发件人 = 电子邮件 |

| Nostr | 通过 `h` 标签自定义群组，群组元数据作为子节点 30000 | 密钥对 (npub/nsec)，中继列表 |

本地持久化存储于 SQLite。消息不会存储在外部服务器上。

## 技术栈

| 部分 | 技术 |

|---|---|

| Shell | Tauri 2，自定义圆角窗口，托盘图标 |

| 后端 | Rust：SQLite (`rusqlite`)、NNTP 客户端、Nostr (secp256k1、tokio-tungstenite) |

前端 | Vue 3 (Composition API)、Vite 6、Photon CSS、自定义 Markdown 渲染器 |

语言 | 德语、英语、法语、俄语、西班牙语、简体中文 |

持久化 | SQLite 数据库，位于 `app_data_dir()/database/core.db`，使用 Schema v4 并支持迁移 |

## 开发

```bash

`npm install`

`npm run tauri dev` # 使用 Rust 后端的应用程序

`npm run dev` # 仅前端，浏览器运行（数据库在内存中）

```

不使用 `tauri dev` 的调试版本会加载 `devUrl`，并需要端口 5173 上的 Vite 服务器。

### 无需访问 Usenet 即可进行测试

本地模拟服务器会响应 `hono` 使用的命令：

```bash

`python3 internal-notes/dev/fake-nntp.py 1119`

```

在设置中：服务器 `127.0.0.1`，端口 `1119`，加密方式“未加密”。

用户名和密码是可选的。然后订阅服务器目录中的 `alt.hono.test`。

```` ### 在没有网络连接的情况下测试 Nostr

```bash

# 本地内存中继

cd src-tauri

cargo run --example dev_relay -- 7777

# 准备配置文件（身份、中继、组）并写入外部 POST 请求

cargo run --example seed_nostr -- /path/to/core.db ws://127.0.0.1:7777

```

在应用程序中，通过 `XDG_DATA_HOME` 将配置文件指向该文件夹，以便

保持实际数据库不变：

```bash

XDG_DATA_HOME=/tmp/hono-nostr ./src-tauri/target/debug/hono

```

以只读模式检查公共中继（不发布任何内容）：

```bash

cd src-tauri && cargo run --example relay_probe

```

###测试

```bash

cd src-tauri && cargo test

node internal-notes/dev/check-locales.mjs # 检查翻译

```

### 翻译

文本位于 `src/renderer/src/i18n/locales/` 目录下。源文件为 `de.json`；如果其他语言缺少某个键，则会显示德语文本。因此，请始终先将新文本添加到 `de.json`，然后再添加到其他五个文件中。

```bash

node internal-notes/dev/check-locales.mjs

```

报告缺失或多余的键、空值、丢失的占位符（例如 `{count}`、`{channel}` 等）以及相应语言的复数形式缺失。

## 构建

```bash

npm run tauri build

```

## 结构

```

src/renderer/ Vue 前端（Vue 根目录）

src-tauri/ Rust 后端、Tauri 配置、数据库命令

internal-notes/ 工作笔记、清单、Usenet 参考资料

```

## 许可证

MIT 许可证，请参阅 [LICENSE](LICENSE)。