# 第三方说明

本文件列出 Codex Atelier 仓库中直接移植、原样收录或随应用打包的第三方代码、字体与数据，以及只作参考、没有引入代码的项目。各上游版权归原作者及贡献者所有；Atelier 仓库其余部分目前尚未指定项目许可证。npm 与 Cargo 依赖遵循各自许可。

## 总览

| 组件                        | 上游与固定版本                                                                                   | 许可                                   | 在 Atelier 中的用法                                                                                | 许可文本位置                                                                |
| --------------------------- | ------------------------------------------------------------------------------------------------ | -------------------------------------- | -------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| magpie 协议与路由核心       | [yetone/magpie](https://github.com/yetone/magpie) `e6f1515`                                      | MIT                                    | 编译为 `atelier-router` 随应用打包；Atelier 自有页面经管理接口读写，原版管理页保留为「引擎控制台」 | `vendor/magpie/LICENSE`；应用包 `licenses/magpie/`                          |
| moejs 及 Unicode 数据       | [MoeForge/moejs](https://github.com/MoeForge/moejs) v0.1.0、CLDR 48.0、Unicode 17.0.0、ICU 78.3  | Apache-2.0；Unicode-3.0                | 经 magpie 编译进 `atelier-router`                                                                  | `vendor/magpie/THIRD_PARTY_NOTICES`                                         |
| atelier-router 其余 Go 模块 | 见下文清单                                                                                       | MIT / BSD / ISC / Apache-2.0           | 编译进 `atelier-router`                                                                            | 各模块源码中的 LICENSE                                                      |
| EndfieldHUD                 | [DDDuoDuo/EndfieldHUD](https://github.com/DDDuoDuo/EndfieldHUD) `19de06a`                        | MIT                                    | Swift 渲染器编译为 macOS 原生环形 HUD；令牌与动效改写为 Vue / CSS                                  | `vendor/endfield-native/LICENSE`；`public/licenses/EndfieldHUD.txt`         |
| GPT小龙娘                   | [Yang-huai406/GPT-Dragon-Girl](https://github.com/Yang-huai406/GPT-Dragon-Girl) v0.3.0 `da64691` | MIT（代码）；美术素材另计              | 原样随应用打包，由「桌宠」页安装和控制                                                             | `vendor/gpt-dragon-girl/LICENSE`、`THIRD_PARTY_NOTICES.md`、`PROVENANCE.md` |
| Cockpit Tools               | [jlcodes99/cockpit-tools](https://github.com/jlcodes99/cockpit-tools) `02498ac`                  | CC BY-NC-SA 4.0                        | `cockpit-session-compat` crate 承担线程可见性与历史索引修复                                        | `src-tauri/crates/cockpit-session-compat/NOTICE.md`                         |
| AiMaMi                      | [borawong/AiMaMi](https://github.com/borawong/AiMaMi)，对齐安装版 1.2.7                          | 公开仓库为 Apache-2.0                  | 维护工具与系统诊断的行为、判定和界面文案对齐对象                                                   | 见下文                                                                      |
| dsh-theme-endfield          | [ymh0000123/dsh-theme-endfield](https://github.com/ymh0000123/dsh-theme-endfield)                | MIT                                    | 早期移植内容已删除；开屏样式仍注明动画节奏源自该项目                                               | 本文件「MIT 许可全文」                                                      |
| HarmonyOS Sans 1.0          | 华为 HarmonyOS Sans 官方字体包                                                                   | HarmonyOS Sans Fonts License Agreement | 未修改，随 macOS 原生 HUD 打包                                                                     | `vendor/endfield-native/Resources/Fonts/HarmonyOS-Sans-LICENSE.txt`         |
| Noto Sans SC 2.004          | [google/fonts](https://github.com/google/fonts)                                                  | OFL-1.1                                | 未修改，随 macOS 原生 HUD 打包                                                                     | `vendor/endfield-native/Resources/Fonts/NotoSansSC-OFL.txt`                 |
| 地图数据                    | Natural Earth 1:50m、NOAA ETOPO 2022                                                             | 公有领域；CC0-1.0                      | 环形 HUD 静态地图                                                                                  | `public/licenses/HUD-map.txt`                                               |

## magpie

### 协议与路由核心

`vendor/magpie` 固定于上游提交 `e6f151507f3c70f483d4bd476fa69faef155fe8c`，直接保留 gateway/provider/routes 的依赖闭包及上游测试；原始 GUI、API、供应商、账号和路由文件保持上游原样；先前的账号适配挂接已撤回。Atelier 仅增加宿主入口、本机认证传输、ChatGPT 用量适配接口，以及暴露原有关闭顺序的 `AtelierShutdown` 方法，改动文件清单见 `vendor/magpie/PROVENANCE.json`。原 MIT 许可、上游第三方声明及来源清单分别保留在 `vendor/magpie/LICENSE`、`THIRD_PARTY_NOTICES`、`PROVENANCE.json`，应用资源中同时保留 MIT 许可与上游第三方声明。真实供应商、订阅与 Desktop 全链路尚未验收。

### 路由展示

模型与连接、供应商、路由、路由组、网关与主工作台是 Atelier 自己的 Vue 页面（`src/features/`），只经 `engine_request` 调用引擎的 `/api/` 接口，不含 magpie 的界面代码或样式。其中「模型与连接」按用户要求参照了 magpie Agent 页的交互结构（行内选模型与接入开关、详情就地展开、批量隐藏；Agent 列表为页面主体，在用的排前，其余可接入的直接列出），代码与样式为 Atelier 自写。「路由」页的蓝图为 Atelier 自绘 SVG，读取引擎的 `gateway/trace` 与 `gateway/history`。

引擎控制台（`/gateway/console`）原样转发 magpie 自带管理页，Atelier 只注入三处：品牌文案替换（`src/features/console/console-branding.js`）、深色配色变量（`console-palette.css`）与 ChatGPT 用量范围限定（`console-chatgpt-scope.js`）。页面内容、布局与功能均来自上游，版权与许可见上一节。早期移植 `routing.css` 片段的 `Routing.vue` 及其许可副本已删除。

### atelier-router 链接的 Go 模块

以下清单来自 `go version -m src-tauri/binaries/atelier-router`，许可按各模块源码中的 LICENSE 文件识别。Go 标准库与运行时同样编译进该二进制，采用 BSD-3-Clause。

| 模块                                     | 版本                                                    | 许可                                                      |
| ---------------------------------------- | ------------------------------------------------------- | --------------------------------------------------------- |
| github.com/MoeForge/moego                | v0.1.0-alpha.1                                          | MIT                                                       |
| github.com/MoeForge/moejs                | v0.1.0                                                  | Apache-2.0                                                |
| github.com/adrg/xdg                      | v0.5.3                                                  | MIT                                                       |
| github.com/clipperhouse/stringish        | v0.1.1                                                  | MIT                                                       |
| github.com/clipperhouse/uax29/v2         | v2.5.0                                                  | MIT                                                       |
| github.com/coder/websocket               | v1.8.14                                                 | ISC                                                       |
| github.com/dlclark/regexp2               | v1.11.5                                                 | MIT                                                       |
| github.com/dustin/go-humanize            | v1.1.0                                                  | MIT                                                       |
| github.com/fsnotify/fsnotify             | v1.9.0                                                  | BSD-3-Clause                                              |
| github.com/gen2brain/h265                | v0.2.4                                                  | MIT；上游说明该许可不涉及 HEVC 专利授权                   |
| github.com/godbus/dbus/v5                | v5.2.2                                                  | BSD-2-Clause                                              |
| github.com/google/uuid                   | v1.6.0                                                  | BSD-3-Clause                                              |
| github.com/klauspost/compress            | v1.18.3                                                 | BSD-3-Clause；部分代码 Apache-2.0                         |
| github.com/mattn/go-isatty               | v0.0.24                                                 | MIT                                                       |
| github.com/ncruces/go-strftime           | v1.1.0                                                  | MIT                                                       |
| github.com/pelletier/go-toml/v2          | v2.2.4                                                  | MIT                                                       |
| github.com/remyoudompheng/bigfft         | v0.0.0-20230129092748-24d4a6f8daec                      | BSD-3-Clause                                              |
| github.com/santhosh-tekuri/jsonschema/v6 | v6.0.3（替换为 `vendor/magpie/third_party/jsonschema`） | Apache-2.0                                                |
| github.com/tidwall/gjson                 | v1.19.0                                                 | MIT                                                       |
| github.com/tidwall/jsonc                 | v0.3.3                                                  | MIT                                                       |
| github.com/tidwall/match                 | v1.1.1                                                  | MIT                                                       |
| github.com/tidwall/pretty                | v1.2.0                                                  | MIT                                                       |
| github.com/wailsapp/wails/v3             | v3.0.0-beta.24                                          | MIT                                                       |
| golang.org/x/image                       | v0.43.0                                                 | BSD-3-Clause                                              |
| golang.org/x/net                         | v0.56.0                                                 | BSD-3-Clause                                              |
| golang.org/x/sys                         | v0.49.0                                                 | BSD-3-Clause                                              |
| golang.org/x/text                        | v0.39.0                                                 | BSD-3-Clause                                              |
| gopkg.in/yaml.v3                         | v3.0.1                                                  | MIT 与 Apache-2.0                                         |
| modernc.org/libc                         | v1.79.0                                                 | BSD-3-Clause；含 musl 等组件，见其 `LICENSE-3RD-PARTY.md` |
| modernc.org/mathutil                     | v1.7.1                                                  | BSD-3-Clause                                              |
| modernc.org/memory                       | v1.12.1                                                 | BSD-3-Clause                                              |
| modernc.org/sqlite                       | v1.61.0                                                 | BSD-3-Clause                                              |

## EndfieldHUD 与原生环形 HUD

来源：[DDDuoDuo/EndfieldHUD](https://github.com/DDDuoDuo/EndfieldHUD)，固定提交 `19de06a45a6fb701cac1be4a1571111a8813b798`，MIT。

- `vendor/endfield-native` 收录原版 Swift 渲染器，由 `scripts/build-native-hud.mjs` 编译为 `libAtelierHUD.dylib`，经 `src-tauri/tauri.macos.conf.json` 打包到应用的 `hud-native/`。不包含上游 `main.swift`，不实例化上游 App Delegate 或服务。本地改动仅为导航模块白名单、标签覆盖和资源路径，源码哈希见 `vendor/endfield-native/PROVENANCE.json`。
- 前端 `src/shared/hud/`、`src/styles/themes/hud.css` 改写了上游的设计令牌、按钮反馈与动效时序，文件头保留署名，说明见 `public/licenses/EndfieldHUD.txt`。
- 环形 HUD 的地图由 Natural Earth 1:50m 国家边界（公有领域）与 NOAA ETOPO 2022 地形（CC0-1.0）生成，二进制路径解码改写自上游 `WorldMapTerrain.swift`，来源见 `public/licenses/HUD-map.txt`。该地图只是界面示意，不代表导航或边界依据。

## 字体

网页界面使用系统字体栈（`PingFang SC`、`Microsoft YaHei`、`system-ui` 与平台等宽字体），不嵌入字体文件。

macOS 原生环形 HUD 随应用打包以下未经修改的字体，文件、哈希与来源见 `vendor/endfield-native/Resources/Fonts/manifest.json`：

- **HarmonyOS Sans 1.0**（Light / Regular / Medium / Bold / Black），Copyright 2021 Huawei Device Co., Ltd.，按 HarmonyOS Sans Fonts License Agreement 使用。该协议允许随软件捆绑分发未修改的字体，要求保留版权声明与协议全文、不得单独再分发或出售字体。协议全文随字体保存在 `HarmonyOS-Sans-LICENSE.txt`。
- **Noto Sans SC 2.004**（可变字重），按 SIL Open Font License 1.1 使用，许可全文保存在 `NotoSansSC-OFL.txt`。

## GPT小龙娘桌宠

来源：[Yang-huai406/GPT-Dragon-Girl](https://github.com/Yang-huai406/GPT-Dragon-Girl)，v0.3.0，固定提交 `da646916d2754fa321c1cde1b4ccf0bb182d6716`。代码采用 MIT（Copyright (c) 2026 MeteorNOX），由 MeteorNOX 的 [DeepSeek-Balance-Whale-Widget](https://github.com/MeteorNOX/DeepSeek-Balance-Whale-Widget) 演变而来，作者与贡献者见 `vendor/gpt-dragon-girl/PROVENANCE.md`。

`vendor/gpt-dragon-girl/` 整个目录随应用打包。Atelier 的改动记录在 `ATELIER-UPSTREAM.json`：安装阶段标记、依赖下载超时与校验、订阅识别，以及改用 Atelier 发布的脱敏额度文件。GPT小龙娘角色美术与动画由该项目另行提供，不在代码的 MIT 许可范围内；Electron 由可选安装器单独下载，保留其自身许可与声明。详见 `vendor/gpt-dragon-girl/THIRD_PARTY_NOTICES.md`。

## Cockpit Tools 与 cockpit-session-compat

来源：[jlcodes99/cockpit-tools](https://github.com/jlcodes99/cockpit-tools)，固定提交 `02498ace91832248f0c6d43f6ea3894a2514aed7`，按 CC BY-NC-SA 4.0 使用与分发：<https://creativecommons.org/licenses/by-nc-sa/4.0/>。

- `src-tauri/crates/cockpit-session-compat/upstream/` 原样保留线程可见性与历史索引修复核心，Atelier 的宿主适配单独位于该 crate 的 `src/`，边界与验证方式见 crate 内 `NOTICE.md`。
- `vendor/cockpit-original/` 仅为源码存档，未接入 Atelier。

## AiMaMi

维护工具（`/maintenance`）与系统诊断以 [borawong/AiMaMi](https://github.com/borawong/AiMaMi) 安装版 1.2.7 为对齐对象：诊断项、判定条件、修复流程与界面文案按其行为逐项核对，由 Atelier 以 Vue 3 / Rust 独立实现，不是上游源码的移植。`src-tauri/crates/maintenance-core/evidence/` 收录了用于核对的安装版反编译片段与常量表，对齐进度见 `docs/research/maintenance-parity-matrix.md`。线程管理的布局也参考了 AiMaMi 线程工作区的截图。

AiMaMi 公开仓库采用 Apache-2.0。

## 终末地风格的视觉参考

“终末地 · 野外终端”皮肤参考了公开的终末地风格界面的视觉语言（纸墨表面、信号色、测绘网格、深色仪表），语义令牌、组件样式和背景渲染器由本项目编写。设计规范的整理与色板建议来自仓库内的 `skills/endfield-ui-design/`，该目录为独立编写的设计参考，不是官方 UI 规范；其中的研究截图仅作研究用途，不进入构建产物。

本项目早先版本曾移植 [ymh0000123/dsh-theme-endfield](https://github.com/ymh0000123/dsh-theme-endfield)（MIT，Copyright (c) 2026 ymh0000123）的等高线运行时、开屏时序与 ENDFIELD 字标样式。其中：

- `src/shared/background/vendor/` 下的等高线运行时及其 Worker 源片段已删除，替换为测绘网格渲染器 `src/shared/background/atelier-background.ts`。
- 开屏样式 `src/styles/themes/endfield-startup.css` 的文件头仍注明动画节奏源自该项目，因此保留其 MIT 署名。

上游许可仅覆盖其原创代码；“明日方舟：终末地”的游戏名称、商标、美术与截图不因任何开源许可获得授权，本项目与其权利方没有关联。

## 只作参考、未引入代码的项目

- **千禧主题**：视觉灵感来自 [MaiBot](https://github.com/Mai-with-u/MaiBot) 的 millennium 主题及其 README 组织方式。Atelier 独立实现界面、封面、图标和 README 素材，没有复制其代码、角色、品牌或素材。
- **路由工业蓝图**：路由页的俯视设备与传送带构图参考了 [Talos Pioneers 的公开蓝图](https://talospioneers.com/ko/blueprints/01kfqf16md079mjj0445phk8b1)，用 SVG / CSS 重绘，不使用原图。
- **行为插件**：[Ponytail](https://github.com/DietrichGebert/ponytail) v5.3.2 与 [Stop That Shit](https://github.com/lennney/stop-that-shit) 0.2.5 均为 MIT。Atelier 只在用户点击安装时从官方仓库下载固定提交，保留上游许可证；它们的实现不在 Atelier 源码或应用包内。固定来源见 `integrations/behavior-plugins.json`。

## MIT 许可全文

以下许可文本适用于这些版权声明：

- Copyright (c) 2026 yetone（magpie）
- Copyright (c) 2026 DDDuoDuo（EndfieldHUD）
- Copyright (c) 2026 MeteorNOX（GPT小龙娘 / dsh-whale-widget）
- Copyright (c) 2026 ymh0000123（dsh-theme-endfield）

```text
MIT License

Copyright (c) <year> <copyright holders>

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
