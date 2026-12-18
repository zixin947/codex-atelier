# 维护工具 · 系统诊断条目矩阵（AiMaMi 1.2.7 对齐基线）

本文件是 `/maintenance` 系统诊断的权威条目表。所有文案取自 `AiMaMi.arm64` 的只读常量区，通过 `asm/*.asm` 中的 `adrp` + `add` 指令定位到具体 check 函数引用的字符串地址，不依赖现有 Atelier 实现反推。

原始提取产物：

- `docs/research/maintenance-evidence/arm64-cjk-constants.txt`：二进制内全部含中文的 UTF-8 常量片段，1,061 条，带文件偏移。
- `docs/research/maintenance-evidence/asm-strings.json`：24 个函数的字符串引用表，含 arm64 虚拟地址。

## 一、返回结构（已确认）

```text
DiagnosticItem  { status, label, fixable }        // detail 另有独立字段
DiagnosticReport { hasIssues, transitionInFlight, items }
FixResult        { fixedIds, failedIds, details }
```

字段名证据：`0x130ce07` 起的常量区连续出现
`fixedIds failedIds details DiagnosticItem status label fixable DiagnosticReport hasIssues transitionInFlight`。

`status` 取值只有 `ok` / `warning` / `error`（`0x130cbbc` 起为 `warning` + `error`；`ok_item` 写 0）。不存在 `skipped`，见第六节「状态取值」。

## 二、过渡态包装（已确认，已实现）

智能路由切换期间，条目 label 会被整体包裹，而不是只在顶部提示：

```text
智能路由正在切换（线程收敛进行中，线程越多/磁盘越慢耗时越长）。
该项是过渡态，收敛完成后会自动消失——请勿在切换过程中点击修复或反复开关。
原始检测：<原始 label>
```

证据：`0x130e015`、`0x130e02b`、`0x130e045` 等条目 id 之后连续出现该模板，末尾接 `原始检测: ` 再拼原始 label。

含义：过渡态的条目 `fixable` 必须为假，且不参与「全部修复」计数。

Atelier：`DiagnosticDialog.vue` 在 `transitionInFlight` 时按该模板改写每行 label，修复计数归零。

## 三、分组（原版前端分组表，29 项具名 + 6 项回退 runtime）

原版前端硬编码分组，未知 id 回退到 `runtime`：

| 组 id     | 中文标签     | 条目数                |
| --------- | ------------ | --------------------- |
| `config`  | 配置         | 12                    |
| `auth`    | 认证         | 4（API 密钥项已移除，当前 3） |
| `runtime` | 运行时与线程 | 12（+6 项未具名回退） |
| `env`     | 环境与磁盘   | 1                     |

原版后端 35 项；Atelier 按 2026-11-12 用户决定移除 `api_key_integrity`，当前 34 项（config 12 / auth 3 / runtime 18 / env 1）。6 项未在前端分组表中的是：`router_postcondition`、`thread_model_catalog_consistency`、`legacy_migrated_threads`、`project_state_integrity`、`router_recovery_record`、`native_off_invalid_openai_thread_models`。

## 四、29 项具名条目文案（有证据）

文案格式为「label 变体 → detail」。同一项多个 label 表示不同状态分支。

### config 组

| id                           | label 变体                                                                                                                                                                                                                                                     | detail / 说明                                                                                                                                                | 证据                                    |
| ---------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------- |
| `config_toml_syntax`         | TOML 语法正常 / TOML 语法正常（空文件） / config.toml TOML 语法错误 / TOML 语法（文件不存在，跳过）                                                                                                                                                            | 可解析；错误时可由系统诊断抢救重建                                                                                                                           | `0x130db57`、`0x130db77`                |
| `config_third_party`         | 无第三方注入残留 / 检测到第三方域名重定向残留 / 检测到第三方工具残留 / 配置无法读取 config.toml / 文件不存在或无读取权限                                                                                                                                       | 修复后写回「已清理第三方注入并重写配置」                                                                                                                     | `0x130da82`、`0x130d360`                |
| `config_profile_conflict`    | 无 legacy 顶层 profile / legacy 顶层 profile 冲突                                                                                                                                                                                                              | Codex 0.134+ 已不再支持 config.toml 顶层 profile；智能路由应改用 model_provider + model_catalog_json 的桌面端路由契约。顶层 profile 配置（文件不可读，跳过） | `0x130ecd1`、`0x130ed15`、`0x130e891`   |
| `config_stale`               | Codex 配置一致性正常 / 路由已关闭但 config.toml 仍有生效的 AiMaMi 路由配置 / 路由已启用但 config.toml 不符合 RouterOn 契约 / Codex 配置一致性（文件不可读，跳过）                                                                                              | 修复后写回「已清理残留注入并重写配置」                                                                                                                       | `0x130ca1d`、`0x130cbbc`、`0x130cbc3`   |
| `router_http_contract`       | aimai1 HTTP-only 路由契约正常 / 缺少 aimai1 HTTP-only provider / 路由已启用，但 config.toml 中没有 [model_providers.aimai1] / Router HTTP 契约（路由未启用，跳过） / Router HTTP 契约（TOML 损坏，等待语法修复） / Router HTTP 契约（config…）                 | 修复后写回「已重新写入 aimai1 HTTP-only 路由契约」                                                                                                           | `0x130e215`、`0x130dbce`                |
| `takeover_backup_orphan`     | 无 takeover 备份残留 / takeover 备份存在（路由启用中，正常） / 路由已关闭但 takeover 备份仍存在（detail：第三方/用户路由配置仍处于 AiMaMi 隔离备份中，应还原后删除备份文件。）                                                                                  | 修复后「已还原 takeover 备份并删除残留备份文件」                                                                                                             | `0x130eba1`、`0x130e594`                |
| `catalog_path_validity`      | Catalog 路径有效 / model_catalog_json 指向非 AiMaMi 路径 / model_catalog_json 指向第三方工具残留路径 / model_catalog_json 指向的文件不存在 / config.toml 缺少 model_catalog_json 引用 / 路由已启用但配置中没有 catalog 路径 / Catalog 路径（路由未启用，跳过） | 修复后「已重新同步 config.toml 中的 catalog 路径」                                                                                                           | `0x130e723`、`0x130edf…`、`0x130dfdf`   |
| `catalog_integrity`          | Catalog 完整 / Catalog 文件缺失 / Catalog 文件为空 / Catalog 缺少 models 数组 / Catalog 文件 JSON 格式损坏 / Catalog 文件无法读取 / Catalog 与卡片模型及历史兼容映射不一致 / Catalog 完整性（路由未启用，跳过）                                                | 缺失与损坏时「路由已启用但 catalog 不存在，Codex 菜单无法显示中转模型」                                                                                      | `0x130d6cb`、`0x130d69f`、`0x130d29b`   |
| `official_catalog_freshness` | 最近一次官方目录获取成功 / 官方目录（当前模式无需获取） / 官方目录刷新失败，未返回替代列表 / 尚未观测到目录请求，不能据此确认官方目录可用 / 等待 ChatGPT 原生目录请求                                                                                          | 已有有效目录由 ChatGPT 原生管理；等待下次原生刷新，无可用目录时不保证混合菜单                                                                                | `0x130f9a4`、`0x130f8ea`                |
| `config_global_validity`     | Codex 配置一致性正常 / 路由目标态存在 N 项偏差                                                                                                                                                                                                                 | 项目状态与配置维度分开报告，偏差由 config_stale 报告                                                                                                         | `0x130ca1d`、`0x101520b52`              |
| `config_access`              | config.toml 可正常读取 / config.toml 尚不存在（正常） / config.toml 无法读取                                                                                                                                                                                   | 无法读取时：路由不探测或刷新 OpenAI Token，登录交给 ChatGPT                                                                                                  | `0x130e215`、`0x130e222`                |
| `config_replace_readiness`   | config.toml 权限未显示只读 / config.toml 为只读 / config.toml 不是普通文件 / 无法检查 config.toml 可替换性                                                                                                                                                     | 只读：Windows 只读属性会导致路由开启/关闭写入 config.toml 时被拒绝访问。请先解除只读属性后重试。非普通文件：不是普通文件，智能路由无法安全原子替换           | `0x130f17b`、`0x130f1a8`、`0x1015216f8` |

### auth 组

| id                           | label 变体                                                                                                                                                                                                                                          | detail                                                                                                                                                                                                               | 证据                                                                  |
| ---------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| `auth_integrity`             | auth.json 正常 / auth.json 不存在 / 文件内容被清空，Codex 无法正常鉴权 / auth.json access_token 为空 / OAuth 凭证缺失，智能路由透传官方模型将返回 401。可能被第三方工具清空 / auth.json 正常（API Key 模式） / auth.json access_token 格式异常      | 不存在：未发现文件型认证；ChatGPT 可能使用系统凭证存储，请在原生客户端确认登录状态。无可用备份：请在 AiMaMi 账号管理中重新登录 ChatGPT 以恢复 auth.json。路由模式不恢复或覆盖 OpenAI 认证，请在 ChatGPT 中管理登录。 | `0x130cc9c`、`0x130cf9d`、`0x130d02b`                                 |
| `api_key_integrity`          | API 密钥完整 / N 个 Provider 密钥缺失 / N 个 Provider 密钥存储异常                                                                                                                                                                                  | 缺失：缺失密钥：…。请在编辑页面重新输入 API Key。异常：密钥读取失败：…。请先检查本地密钥存储及目录权限后重试，读取失败不等于密钥缺失                                                                                 | `0x130b5a0`、`0x1015203b4`、`0x101520302`、`0x10152033e`              |
| `auth_token_expiry`          | 路由不探测或刷新 OpenAI Token，登录交给 ChatGPT / Token 过期检测（无 auth.json，跳过） / Token 过期检测（无法读取，跳过） / Token 过期检测（JSON 损坏，跳过） / Token 过期检测（API Key 模式，不适用） / access_token 为空 / 无法解析 access_token 过期时间 / access_token 已过期且无 refresh_token / access_token 已过期 / access_token 将在 N 分钟后过期 / access_token 有效（剩余 N 小时） / access_token 有效（剩余 N 天 N 小时） | 无法解析 exp：token 格式异常，无法提取 exp claim。已过期且有 refresh_token：有 refresh_token，账号管理页刷新或切换账号即可自动续期。已过期且无 refresh_token：需要重新登录 ChatGPT                                   | `0x130d4b2`、`0x130d537`、`0x1015203f4`、`0x101520451`、`0x101520479` |
| `router_unlock_auth_residue` | NativeOff：无虚拟账号残留 / 路由已关闭但虚拟账号 auth 仍残留 / 路由已关闭但虚拟账号恢复文件仍残留；Native：真实账号模式无受管认证残留 / 真实账号模式仍有 AiMaMi 受管认证残留；NoAccount：原生无账号模式正常，未接管用户认证 / 无账号模式仍有 AiMaMi 受管认证残留 | 可安全执行修复以收敛 NativeOff 状态。已残留时 Codex 可能误以为当前是可用账号，但官方模型透传会失败；应恢复真实 auth 或删除虚拟 auth                                                                                  | `0x130f9be`、`0x130f976`                                              |

### runtime 组

| id                                        | label 变体                                                                                                                                       | detail                                                                                                                                                                                                                                                                                   | 证据                                                                                   |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `proxy_running`                           | 本地代理运行中 :端口 / 本地代理（智能路由未启用，跳过检测） / 本地代理未运行                                                                     | 未运行：请重启 AiMaMi 让代理自动拉起                                                                                                                                                                                                                                                     | `0x130ce07`、`0x1015201dc`、`0x130ce22`                                                |
| `thread_missing_rollouts`                 | 无示例线程 rollout 文件完整 / N 条活跃线程缺少 rollout 文件                                                                                      | 线程数据（数据库不存在，跳过）                                                                                                                                                                                                                                                           | `0x130f0f2`、`0x101521442`、`0x130dcc1`                                                |
| `thread_history_integrity`                | 线程历史结构自洽 / 已检查部分未发现结构异常（完整 N 条，部分检查 M 条） / 线程历史结构存在异常（detail 由 N 条记录结构异常 / N 条历史继承引用指向已不存在的 rollout / N 条无法读取 组成） | 本轮完整检查 N 条，另有 M 条仅部分检查（结论仅对已检查部分成立）。另有 M 条历史文件缺失，已交由「线程缺历史文件」单独报告。这些线程可能无法正常分页打开；AiMaMi 不会自动改写历史，请从备份恢复。                                                                                         | `0x130f288`、`0x101521735`、`0x101521796`、`0x1015217ea`、`0x101521803`、`0x101521852` |
| `thread_provider_consistency`             | 未发现失效的 AiMaMi 线程 provider / 无法完整读取线程数据库                                                                                       | 仅核对 AiMaMi 管理的引用；其他原生、企业或自定义 provider 保持原样，不由本地定义缺失推断无效。                                                                                                                                                                                           | `0x130dcc4`                                                                            |
| `thread_model_catalog_consistency`        | （无独立文案，回退 runtime）                                                                                                                     | 与 Catalog、卡片模型及历史兼容映射比对一致性                                                                                                                                                                                                                                             | `0x130e077`                                                                            |
| `thread_poisoned_instructions`            | 线程系统提示健康（数据库不存在，跳过） / 线程系统提示健康（已检查 N 个） / 无法完整读取线程索引 / N 条线程无法检查系统提示 / N 条线程的系统提示异常（污染 P，缺失/为空 M） | 异常：审批提示词污染会让线程只返回裁决 JSON；系统提示缺失或为空会让官方续聊返回 Instructions are required。修复会先备份，再从正常线程恢复系统提示；找不到完整模板时使用最小安全提示。示例：…（另有 N 条线程无法检查，保持原样）                                     | `check_thread_poisoned_instructions` @`0x10039b888`                                    |
| `thread_response_item_ids`                | 线程调用项 ID 健康（已检查 N 个） / 线程调用项 ID 健康（数据库不存在，跳过） / 无法完整检查线程调用项 ID / N 条线程无法检查调用项 ID / N 条线程包含 M 个旧版调用项 ID | 无法检查：这些 rollout 无法完整读取，未做任何修改；示例：…。异常：旧版 AiMaMi 曾为工具搜索和自定义工具写入官方不接受的 ID 前缀……示例：…（另有 N 条线程无法检查，保持原样）                                                                                                         | `0x101521916`、`0x130f2d6`、`0x101521947`、`0x10152196c`、`0x1015219b1`                |
| `legacy_migrated_threads`                 | 旧版线程迁移（数据库不存在，跳过） / 无旧版线程迁移残留 / N 条线程被旧版迁移标记，可能无法正常显示                                               | 路由关闭：旧版 AiMaMi 或第三方工具将这些线程的 provider 改为了内部路由标识，导致线程在 Codex 中丢失或无法对话。修复后将恢复为官方 provider。路由开启：路由开启中不会把 aimai1 视为残留；若仍检出旧 provider，请先关闭路由再执行修复。 | `0x130ef27`                                                                            |
| `db_orphan_providers`                     | 线程数据（数据库不存在，跳过） / 未发现失效的 AiMaMi 线程 provider                                                                               | 与 thread_provider_consistency 共享文案区                                                                                                                                                                                                                                                | `0x130da82`、`0x130ddbf`                                                               |
| `rollout_orphan_providers`                | 无第三方注入残留 / 检测到第三方域名重定向残留                                                                                                    | 与 config_third_party 共享文案前缀                                                                                                                                                                                                                                                       | `0x130da95`                                                                            |
| `residual_manifest`                       | 无残留迁移 manifest / 路由已关闭但迁移 manifest 未归档 / 迁移 manifest 存在（路由启用中，正常）                                                  | 未归档：可能上次关闭中断，清理后不影响功能。修复后「已将残留 manifest 归档到 history」                                                                                                                                                                                                   | `0x130d8bc`、`0x130d8d4`、`0x130d8ff`、`0x130d300`                                     |
| `residual_cache`                          | 无残留 relay-state-cache / relay-state-cache 正常 / relay-state-cache 引用了已删除的 provider / relay-state-cache 文件无法读取                   | 引用已删 provider：清理后下次路由开关会重新缓存。修复后「已删除 relay-state-cache」                                                                                                                                                                                                      | `0x130d16a`、`0x130d185`、`0x130d19d`、`0x130d1f7`、`0x130cd6d`                        |
| `codex_process_state`                     | Codex 运行中 / Codex 未运行 / 已运行超过 7 天，建议重启 Codex                                                                                    | 未运行：当前未检测到 Codex 进程。如需使用智能路由，请先启动 Codex。运行中详情含「运行时长：N 天 N 小时」                                                                                                                                                                                 | `0x130dc26`、`0x130dc39`、`0x101520903`、`0x1015208e2`                                 |
| `state_db_relocation`                     | 线程数据库位置正常 / sqlite/ 子目录留有 N 本非当前线程数据库 / 检测到双布局线程数据库 / 检测到 N 个旧版线程数据库残留                              | 双布局：Codex 未通过 sqlite_home 明确当前数据库目录，AiMaMi 将保留两处数据库，避免在锁竞争或版本切换期间误删仍在使用的线程库。根目录孤儿库：通常是旧版 Codex 迁移后留下的废弃库，Codex 不会再读它，删除或保留都不影响当前线程，但它的记录仍会被「线程缺历史文件」「provider 未收敛」计入 | `0x130d9c7`、`0x130dedf`、`0x101520a64`、`0x101520d01`                                 |
| `router_recovery_record`                  | 路由恢复记录可正常读取 / 路由恢复记录需要单独处理                                                                                                | 恢复标记已保留；请重试当前路由开关或修复目标态，重新验证并提交后才可自动启动 ChatGPT                                                                                                                                                                                                     | `0x130d966`、`0x130d97c`、`0x130e3dc`                                                  |
| `router_postcondition`                    | RouterOn 目标态稳定 / NativeOff 目标态稳定 / 目标态非配置维度稳定（配置偏差由 config_stale 报告） / 路由提交仍待确认                             | 待确认时不得自动启动 ChatGPT                                                                                                                                                                                                                                                             | `0x130e3dc`、`0x130e489`                                                               |
| `project_state_integrity`                 | Codex 项目索引正常 / Codex 项目索引异常 / 项目索引需要修复 / Codex 项目索引无法体检 / Codex 项目索引无法读取                                     | 输出含 roots / active_roots / hints 计数与 cwd_backfill；读取失败：读取线程库失败 / .codex-global-state.json 读取失败，项目入口/线程归属可能异常                                                                                                                                         | `0x130f062`、`0x1015212c3`、`0x101521332`、`0x10152134d`                               |
| `native_off_invalid_openai_thread_models` | NativeOff 官方线程模型正常 / NativeOff 官方线程模型检查（路由启用中，跳过） / N 条旧对话保留了中转模型选择（status 仍为 ok）                     | 残留：关闭路由只撤除中转注入，不改过去的对话和模型设置。需要继续这些对话时，请在 ChatGPT 中选择模型。示例：…                                                                                                                                                                             | `0x130e11b`、`0x130f700`、`0x130f7ba`                                                  |

### env 组

| id                    | label 变体                                                                                                                                                                    | detail                                                                                                                                                                                                  | 证据                                                                                                |
| --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| `codex_home_writable` | 文件系统正常（剩余 N） / 文件系统正常（空间检测不可用） / 文件系统异常（N 处问题） / 只读 / 目录不存在 / 目录不可写 / 磁盘空间严重偏低（剩余 N） / 磁盘空间严重不足（剩余 N） | 空间阈值：不足 1 GB 时普通读写仍可能成功，但批量线程迁移会在写入前单独校验所需临时空间；不足 100 MB 请尽快清理；不足 10 MB 时 ChatGPT 和 AiMaMi 可能无法安全写入数据。state_5.sqlite 无法以…模式打开：… | `0x130d87c`、`0x101520587`、`0x101520c36`、`0x101520c0d`、`0x101520bea`、`0x130e4e9`、`0x10152055b` |

## 五、修复序列（fix_all @`0x1003a69d8`，2026-12-13 逐段核对）

旧版本节依据 08 号文档和 `0x130dfea` 常量写的「派发顺序」不是 fix_all 的执行顺序，已作废。逐段核对反编译后的实际顺序：

1. 跑一次 `run_diagnostics_with_mode`。
2. 组待修集合：`fixable`（+0x60 字节）为真且 status（+0x18 String）不是 `ok`。集合为空时返回「所有项目正常，无需修复」。
3. `fix_requires_quiet_window` 判定静默窗口。
4. 直接修复，各自只在集合内才执行：`auth_integrity` → `router_unlock_auth_residue` → `takeover_backup_orphan`。
5. 配置步骤（fixId `prepare_config`），各自只在集合内才执行：`config_toml_syntax` → `config_third_party` → `config_profile_conflict` → `config_stale`。`config_stale` 步骤把 resync 与路由开启标志（`*(param_3+0x16c)`）做或运算。`router_http_contract`、`catalog_*` 并入最后唯一一次 resync，不单独派发。
6. 孤儿收养（@`0x1003a9284`）：集合含 `db_orphan_providers` 或 `rollout_orphan_providers` 时调 `RepairAudit::fix`，传入可能缺席的预备目录（param_7）。失败只记「orphan thread adoption: {e}」并继续。
7. 11 个普通项，顺序取 rodata `@0x10181b9d0`（已解码，与 Atelier `ORDINARY_ORDER` 一致）：`thread_missing_rollouts`、`thread_provider_consistency`、`thread_model_catalog_consistency`、`thread_poisoned_instructions`、`thread_response_item_ids`、`legacy_migrated_threads`、`residual_manifest`、`residual_cache`、`config_global_validity`、`project_state_integrity`、`state_db_relocation`。

其它结论：

- `.fix-db-orphan.` 只出现在 FnMut 闭包 @`0x1003d4060` 里，用于按文件名过滤（StrSearcher），不是独立步骤。
- Manager @`0x100683244` 在全部修复模式下，目录准备失败只产生警告（常量 `0x151f356`「孤儿任务目录准备未完成」），不中止批次。
- resync 后复检仍异常时，原版按项追加「: resync 后复查仍异常」（`0x1522c3c`）。

### 2026-12-14 用户裁定的进程策略偏离

原版会强制结束所有相关进程。Atelier 的项目红线禁止强杀，用户裁定「只拦截持有目标库的进程」。修复仅向固定 bundle `com.openai.codex` 发送 `osascript` 正常退出请求。退出范围由 `/Applications/ChatGPT.app/Contents/MacOS/ChatGPT` 及 `ps` 的 PPID 链确定，包括退出期间仍存活的子孙进程。超时就中止并报告，不向任何 PID 发信号。保持原有的 700 ms 连续静默要求与 80 ms 静默轮询间隔。

2026-12-14 用户裁定先量再定。原版在 5 秒后允许强杀，Atelier 禁止强杀，不能沿用这一上限。真实 ChatGPT 连续三轮正常退出，按 100 ms 轮询，主进程分别用时 5.842、5.959、5.659 秒，整棵树分别用时 5.952、6.083、5.659 秒。按整树最大值 6.0828 秒乘 1.5、向上取整且至少 10 秒，正常退出上限改为 **10 秒**。进程树一清空即继续，超时中止。重开到窗口出现分别用时 4.644、3.599、4.029 秒，单独记录。

静默窗口开始、首写前、窗口内轮询及最后复查均按本次目标库（含 `state_5.sqlite`、`-wal`、`-shm`）的实际打开文件核对。树外进程持有目标库时中止，列出 PID 和可执行路径，提示手动关闭。曾在窗口内观察到的持有者即使随后退出也不能使本轮通过。未持有目标库的 CLI、app-server、node_repl 等不退出、不等待，打开其它 `CODEX_HOME` 的库也不构成阻断。

同日用真实 ChatGPT 和三份独立克隆测试 release 包，每份均有 452 个历史文件，约 789 MB。从点击「全部修复」到报告可见（包括预览），冷读三次为 13.852、16.505、12.879 秒，重新注入后的热读为 12.808、12.384、12.714 秒。克隆中实测退出及持库检查为 1.661–2.834 秒，重启代码等待 0.187–0.315 秒，窗口实际出现用时 2.408–4.880 秒，后者单列。每轮确认 8 项修复，第三方配置表头与两项孤儿收养按故障设定报告失败。真实目录只测停启，未在其中执行修复。

## 六、与 Atelier 现状的差异清单

| 差异         | 现状             | 原版                                                     |
| ------------ | ---------------- | -------------------------------------------------------- |
| 条目数       | 34               | 35（`api_key_integrity` 按用户决定移除）                 |
| 条目 id 集合 | 二进制集合减去 `api_key_integrity` | —                                      |
| 分组标签     | 已对齐           | 配置 / 认证 / 运行时与线程 / 环境与磁盘                  |
| 条目文案     | 34 项取原文（AiMaMi 显示为「旧版工具」） | 由 `every_label_matches_the_public_display_text` 固定（AGENTS.md 写作 `every_label_matches_the_original_constant_text`，实际函数名以此为准） |
| 过渡态       | 已对齐           | 逐条包裹 label 并附「原始检测：」                        |
| 单项修复     | 已对齐           | 一键执行，无预览                                         |
| 修复后       | 已对齐           | 自动复检并重渲染                                         |
| 全部修复按钮 | 已对齐           | 「全部修复（N 项）」，N 为 fixable 且非 ok 的条目数      |
| 全部正常态   | 已对齐           | 直接显示对勾与「恭喜您，目前诊断一切正常。」             |

判定条件逐项结论见第八节（2026-12-12 逐函数核对）。

### 状态取值（2026-11-10 已统一）

原版 `DiagnosticItem.status` 只有两个字节值：`0 = ok`、`1 = 非 ok`，序列化名为 `ok` / `warning` / `error`。
证据：`asm/ok_item.asm` 中 `strb wzr, [x22, #0x60]` 写入 0；`run_diagnostics_with_mode.asm:1003841a8`
写入 1；常量区 `0x130cbbc` 为 `warning` + `error`。

因此「跳过检测」在原版是 **ok**，不是独立状态。Atelier 此前自造的 `skipped` 与 `unknown`
已全部并入 `ok`（跳过类）与 `warning`（未确认类）。前端 `DiagnosticStatus` 同步收紧为三值，
并由 `every_label_matches_the_public_display_text` 与 `groups_match_the_original_frontend_table` 守住。

## 七、未恢复与待用户裁定的部分

### 7.1 `router_postcondition`：提交确认条件（已裁定 A3 / B2 / C1）

原版流程（`run_diagnostics_with_mode` @`0x10037e464` C:1333-1570）：

1. 调 `transition_journal::commit_pending(home)`。返回 true 时报 warning，label「路由提交仍待确认」，detail「恢复标记已保留；请重试当前路由开关或修复目标态，重新验证并提交后才可自动启动 ChatGPT。」，fixable=1。读取出错时原版丢弃错误，继续第 2 步。
2. 否则调 `verify_invariants_with_depth(home, !enabled, Full)` 得到 issues，再跑一次 `check_config_stale`：
   - config_stale 为 ok：issues 为空 → ok「RouterOn 目标态稳定」或「NativeOff 目标态稳定」；不为空 → 路由启用时 error、关闭时 warning，label「路由目标态存在 {n} 项偏差」（`0x101520b52`），detail 为 issues 以「；」拼接。
   - config_stale 不是 ok：先剔除配置维度的 issue（偏差交给 config_stale 报）；剩余为空 → ok「目标态非配置维度稳定（配置偏差由 config_stale 报告）」（`0x10130e4a2`）；否则同上报偏差。

裁定与实现（`native_manager.rs` `router_postcondition`）：

- A3：原生记录 `codexmate/relay` 与 Atelier 网关记录 `app_root/gateway` 任一处于 `committing` 就报「路由提交仍待确认」。
- B2：转换记录读取失败报 warning「路由提交状态无法确认」，不当作已提交。
- C1：不变量用 Atelier 现有 `verify(…, Depth::Full)`，`InvariantDim::Config` 视为配置维度，与 `config_stale` 联动的分支和 label 取原版常量；group 回退 runtime。
- D：fixable 只在能建出修复计划时为真（不再写死 1，也不再只看 `s.router.is_some()`）。
- 路由关闭时，Atelier 契约与原生关闭态两套复检都会跑线程 provider 检查；合并时相同偏差只计一次（2026-12-13 修正，此前同一条偏差会报「2 项偏差」）。

证据：`decomp-run_diagnostics_with_mode.c:1333-1570`；`evidence/manager/ensure_pending_commit_matches.c`、`manager_has_confirmed_target_state.c`、`asm/report-predicates.asm`。

### 7.2 `project_state_integrity`：索引算法适用范围（已裁定 P1）

- 1.2.7 的旧版全局索引算法已在 core 恢复并接入生产检测：单活动库评分、roots/hints 合成、cwd 回填（`evidence/project-state/README.md`；check @`0x100391c44` / fix @`0x10038e4b8`，`project_state.rs` 的 `diagnostic` 调 core `check_project_state_integrity`）。
- 待裁定的是新版 Desktop 的账号隔离项目格式（`electron-owner-value:<字段>:<owner>`、`electron-renderer-content-owner` 等键）。1.2.7 不认识这种格式；Atelier 的证据来自 Desktop app.asar，不来自 AiMaMi 二进制。当前做法：检测到该格式就进只读的 `project_state/account.rs` 分支（核对 owner 与当前 auth、核对已迁移的项目库），不修复；核对失败报 warning「Codex 项目索引无法读取」。
- 选项：
  - P1 保持现状，只读核对、不修复（已采用）。
  - P2 视为不适用，直接 ok（符合原版「跳过=ok」的口径，但不再核对账号归属）。
  - P3 照 1.2.7 旧算法体检和重建：会把账号隔离字段改写成全局索引，可能破坏真实项目数据，不建议。
  - P4 依据 app.asar 证据为新格式另做修复：超出 1.2.7 对齐范围，需要另开任务。

### 7.3 其余未恢复

1. `router_http_contract` 的契约细项：分支和 label 已对齐 `check_router_http_contract` @`0x100387550`；细项清单（端口、`env_key=ATELIER_GATEWAY_TOKEN`、`/v1` 等）是 Atelier 网关契约，原版 aimai1 的细项没有逐条恢复。
2. `thread_response_item_ids` 的示例取值：示例取前 5 个、以「、」连接（C:2686-3016），Atelier 用线程 id；`from_iter` 闭包具体取哪个字段没有逐行核对。
3. `thread_history_integrity` 的第二个「部分检查」标志（C:1588 的 `local_270`）字段含义没有识别，Atelier 把线程窗口截断并入这一分支。
4. ~~12 项 step 修复各自的前置条件~~：已解决，见第五节。`.fix-db-orphan.` 不是步骤，只是文件名过滤闭包。
5. ~~`fix_requires_quiet_window` 的 ID 表~~：已解决。把 @`0x10037d594` 的机器码连同跳转表原样执行，逐个 id 取得返回值，固定在 `policy.rs` 的 `quiet_window_parity` 测试里，与当前实现逐项一致。唯一差异是 `thread_history_integrity`：原版返回 2（未知，原版不修历史），Atelier 的历史恢复会改写 rollout，所以要求静默窗口。

## 2026-11-12 实机修复与范围调整

- 用户明确删除 API 密钥完整性检查（不属于修复范围），当前生产诊断 34 项；不读取旧版密钥。
- 全量流式观察实机覆盖 145/145 线程，约 596 MB 解压数据，无预算缺口或读取错误。
- 备份佐证恢复一个损坏历史：150 处 LF 恢复为 U+2028；525 条严格 JSON 记录，其他字节和新增记录保留。
- 旧 Rollout provider 已恢复为经配置验证的 openai_https，当前 gpt-6.1-sol 保留。
- 最终安装版实机诊断摘要 34 项均 ok；不代表上游生成、所有维护页功能或所有故障分支均已验收。
- Provider 修复已写入但首次结果刷新出现来源变化错误，随后独立复检通过；该刷新竞争仍需单独回归。
- 最新前端 111 测试和类型检查通过；提交前 Rust 全量 582 通过、4 忽略，maintenance-core 全套通过。

## 八、判定条件逐项结论（2026-12-12）

「本轮」= 本次逐函数核对后改了判定或文案；「前期」= 此前已核对、本轮没有重新逐行复核；「core」= 判定在 `maintenance-core`，代码注释里带原版地址。行号 C:n 指 `pseudocode/decomp-run_diagnostics_with_mode.c`。AiMaMi 字样在显示文案里一律写作「旧版工具」。

| # | id | 结论 | 证据 | Atelier 适配 / 差异 |
| - | -- | ---- | ---- | ------------------- |
| 1 | `config_toml_syntax` | 已对齐（前期） | `0x130db57`、`0x130db77` | — |
| 2 | `config_third_party` | 已对齐（前期） | `check_config_third_party`（C:1329 调用）、`0x130da82` | — |
| 3 | `config_profile_conflict` | 已对齐（前期） | `check_config_profile_conflict`（C:1330）、`0x130ecd1` | — |
| 4 | `config_stale` | 已对齐（前期） | `check_config_stale`（C:1331）、`0x130ca1d` | — |
| 5 | `router_http_contract` | 分支与 label 已对齐（本轮）；契约细项未恢复 | `check_router_http_contract` @`0x100387550` | 细项见 7.3-1。此前路由未启用时报的是「契约正常」，现改为「Router HTTP 契约（路由未启用，跳过）」 |
| 6 | `takeover_backup_orphan` | 已对齐（本轮修正） | `check_takeover_backup_orphan` @`0x10038fafc` | 此前三个分支共用 ok 文案，warning 时也写「无残留」 |
| 7 | `catalog_path_validity` | 已对齐（前期） | `0x130e723` | — |
| 8 | `catalog_integrity` | 已对齐（前期） | `0x130d6cb` | — |
| 9 | `official_catalog_freshness` | 已对齐（前期） | `0x130f9a4`、`0x130f8ea` | — |
| 10 | `config_global_validity` | 已对齐（前期） | `0x101520b52` | — |
| 11 | `config_access` | 已对齐（前期） | `0x130e215` | — |
| 12 | `config_replace_readiness` | 已对齐（本轮） | C:994-1196 | 用 lstat：符号链接按「不是普通文件」报 error（Atelier 写配置时拒绝经符号链接替换） |
| 13 | `auth_integrity` | 已对齐（本轮） | `check_auth_integrity` @`0x100375360`；路由启用分支 C:963-981 | keyring/ephemeral 不再一律改判 ok，按文件实际状态报，只是不提供文件恢复；fixable 还要求修复计划可建 |
| 14 | `auth_token_expiry` | 已对齐（本轮） | C:3940-4332 | 分钟、小时、天的取整与原版一致；路由模式读不到时报 warning（原版没有这个分支） |
| 15 | `router_unlock_auth_residue` | 已对齐（本轮修正） | `check_router_unlock_auth_residue` @`0x100397070` | 三种路由模式各有 ok/error 文案；NoAccount 残留 fixable=0（check 反编译 C:235-239） |
| 16 | `proxy_running` | 已对齐（本轮修正） | C:1300-1330 | 此前 label 固定为「本地代理运行状态」 |
| 17 | `thread_missing_rollouts` | 已对齐（core），一处 Atelier 适配 | `check_thread_missing_rollouts` @`0x1003921a4` | 候选线程另含配置验证过的官方 provider 别名（如 `openai_https`），见「2026-12-13」节；隔离只置 `archived = 1`，不改 provider |
| 18 | `thread_history_integrity` | 已对齐（本轮），一处红线适配 | C:1586-1780 | 部分检查：原版报 ok，Atelier 用同一 label 报 warning（未检查部分不在别处报告，红线 4）。缺历史文件、无 rollout_path 的行按原版交给 #17。全量流式路径此前不产出示例（显示「无示例」），已补齐 |
| 19 | `thread_provider_consistency` | 已对齐（core） | @`0x1003a5d7c` | — |
| 20 | `thread_model_catalog_consistency` | 已对齐（core） | @`0x10039d6e4` | — |
| 21 | `thread_poisoned_instructions` | 已对齐（本轮），一处 Atelier 适配 | `check_thread_poisoned_instructions` @`0x10039b888`；C:2610-2686 | 只查活跃主线程、按 rollout 路径去重；迁移快照不再计入检测（快照只在修复侧处理）；fixable 还要求修复计划可建。`base_instructions` 为 null 或缺键按健康处理（原版 @`0x100393c6c` 判缺失），见「2026-12-13」节 |
| 22 | `thread_response_item_ids` | 已对齐（本轮）；示例取值未逐行核对 | `inspect_thread_response_item_ids`；C:2686-3016 | 见 7.3-2 |
| 23 | `legacy_migrated_threads` | 已对齐（本轮） | @`0x100391470`；C:1782-1840 | 原版数据库打开或查询失败时静默跳过，Atelier 报 warning「无法完整读取线程数据库」 |
| 24 | `db_orphan_providers` | 已对齐（core）；收养模型规则 2026-12-14 恢复原版 | @`0x10037c310`；收养 `fix_orphan_thread_providers_with_catalog` | 见「克隆注入实测」第 6 条 |
| 25 | `rollout_orphan_providers` | 已对齐（前期） | @`0x1003a4ba8` | — |
| 26 | `residual_manifest` | 已对齐（本轮） | C:3017-3345 | 原版只有 `codexmate/relay` 一条路径；Atelier 另声明了网关路径，两条各按所属路由判定；路由状态读不到时报 warning |
| 27 | `residual_cache` | 已对齐（本轮），纠正 12 号文档 | C:3017-3345 | 判据是 `entries[].model` 以 `aimami_relay_` 开头且不在有效 provider 集合里，不随路由开关；12 号文档写的「随 manifest 模式判定」与反编译不符。删除仍受所属路由门控 |
| 28 | `codex_process_state` | 已对齐（前期） | `0x130dc26`、`0x1015208e2` | — |
| 29 | `state_db_relocation` | 已对齐（本轮） | C:4858-5230 | 备份路径写 Atelier 的 `maintenance/state-db-backups/`（原版为 `relay/state-db-backups/`） |
| 30 | `router_recovery_record` | 已对齐（本轮） | `ensure_recovery_records_allowed` @`0x10033ba1c`；C:874-960 | 另对 Atelier 网关转换记录做 `read_checked`；在途记录只影响 `transitionInFlight` |
| 31 | `router_postcondition` | 已对齐（2026-12-13，按 7.1 裁定） | C:1333-1570 | 见 7.1 |
| 32 | `project_state_integrity` | 旧格式已对齐；账号隔离新格式按 P1 只读核对 | @`0x100391c44` / `evidence/project-state/` | 见 7.2 |
| 33 | `native_off_invalid_openai_thread_models` | 已对齐（本轮） | C:2040-2610 | 有残留时按原版报 ok，label 带计数，不提供修复 |
| 34 | `codex_home_writable` | 已对齐（前期） | `0x130d87c`、`0x101520587` 等 | — |

本轮验证：`cargo test --manifest-path src-tauri/Cargo.toml -- --test-threads=1` 588 通过、4 忽略；`cargo test --manifest-path src-tauri/crates/maintenance-core/Cargo.toml` 全部通过。

## 2026-12-13 实机：Codex 运行中诊断、官方 provider 别名与 null 系统提示

打包版在 Codex Desktop 与 T3 Code 同时使用 `~/.codex` 的情况下实测。修复前已对整个 `~/.codex` 做 APFS 克隆和三个 SQLite 的一致性备份（`manual-backups/codex-20261213-214606/`）。

1. **诊断永远转圈**：活跃 rollout 被持续追加，严格观察在 `validate()` 报「history changed during observation」，整轮作废。只读报告改为容忍追加：普通 `.jsonl` 只读到打点时的长度，读完后若同一 inode 只增长且前缀落在记录边界则接受；`validate()` 对增长过的文件重算已读前缀的 SHA-256，不一致（原地改写、截断）仍判失败；`.zst` 不容忍任何变化。修复的预览与写入仍走严格观察。实测诊断 2.6 秒完成。
2. **官方 provider 别名**：用户配置 `model_provider = "openai_https"`（`requires_openai_auth`、无 base_url，`native_off_provider_target` 验证为官方）。原版只认字面 `openai`，221 条活跃线程全部被跳过，16 条缺历史文件的线程报「完整」。现在仅 #17 的候选集合额外接受该别名；#19 provider 收敛仍只认 `openai`，不会把 `openai_https` 改写成 `openai`。路由复检（`inspect_validated_provider_target`）里，别名只用来确认配置指向官方端点；线程比对同样只认 `openai`，历史写着别名的线程按原生门限（`0x1008b799c`）跳过（2026-12-13 克隆实测后修正，见下节）。
3. **null 系统提示**：官方 Codex（cli 0.130–0.169）多数会话写 `base_instructions: null`，恢复时使用模型默认提示。原版判为缺失并用其它线程或最小兜底提示改写，会把 134 条正常线程钉死到无关提示。现在 null/缺键为健康；只有对象内文本为空才算缺失。
4. **实机结果**：修复前 error 4 项（#17、#19 误报、#21 误报 134 条、#18）；修复 #17 隔离 16 条后，ChatGPT 自动退出（22:18:32）并重启（22:19:00），复检只剩 #18。
5. **#18 剩余 1 条为真实缺失**：线程 `01a100f1-ad51-79a0-9f91-9a4640775484` 的分段 rollout（`<thread>_<segment>` 命名）继承自分段 `01a100fe-2d1d-71b2-a66b-2e657436666f`，该分段在磁盘、索引和所有备份中都不存在。38 个分段文件中其余 37 个引用均可解析。按原版语义不自动改写历史。
   - 2026-12-18 补充：原始分段文件确实不存在，但 `thread_history_1.sqlite` 的投影表仍留有该分段 6 轮 106 条（继承范围内 5 轮），含消息与命令文本，不含完整原始记录，不足以重建 rollout。
   - 同日调整 Atelier 附加提示：原先不论原因都写「无可确证备份，不猜测恢复历史」，与原版句子「请从备份恢复」矛盾。现按原因分开：损坏记录说明没有可佐证的备份；继承文件缺失则说明缺的是较早一段、无法补回、可归档。判定条件、原版文案与可修复条件未变。

## 2026-12-13 克隆注入实测：修复侧

在 `cp -c -R ~/.codex` 得到的克隆里注入 8 类故障（第三方残留与 legacy profile、旧版 provider、孤儿 provider、缺历史文件、系统提示被清空、残留 manifest 等），打包版用 `CODEX_HOME` 指向克隆跑诊断和全部修复。真实 `~/.codex` 的关键文件指纹与测试前一致；克隆和注入原件（含凭据副本）已删除。

1. **目录准备失败中止整批**：注入的 `profile = "missing_profile"` 让 Codex 的 `config/read` 失败，Atelier 在预览阶段就整体报错。原版只警告「孤儿任务目录准备未完成」，孤儿收养单独失败、其余照常（第五节第 6 步）。已修正，测试 `all_mode_orphan_catalog_failure_fails_only_the_orphan_adoption`。
2. **批次中途误判过期**：普通项子票据在执行到该步时又按预览时间判一次 5 分钟时限，克隆冷读让批次跑了约 9 分钟，`residual_manifest` 报「修复预览已过期」。现在时限只在入口查（单项 `apply`、`apply_under_manager`、批次入口），批次内部的普通阶段不再重查；外部改动仍由源指纹拦截。测试 `confirmation_window_is_checked_at_entry_not_by_later_batch_stages`。
3. **别名历史让批次后继复检失败**：配置用 `openai_https`，旧版工具孤儿线程的历史也写着 `openai_https`。#19 按原版跳过它，孤儿收养又失败时，路由关闭的后继复检却把别名折算成 `openai` 报 DB 偏差，整批作废，恢复也被拒绝（「需重新检测」）。现在复检与 #19、批次预审同一口径（见上节第 2 条）。测试 `alias_history_orphan_does_not_fail_the_native_off_resync_gate`、core `validated_alias_history_stays_outside_the_native_gate`。
4. **与原版一致、不改**：`config_third_party` 注入的是 `[provider_router]` 表头段，原版修复只删根级键，复检仍异常并报「config_third_party: resync 后复查仍异常」；`thread_response_item_ids` 遇到需要扩展定长记录的 rollout 不可修复。
5. **测试方法注意**：Atelier 用 `/usr/bin/open` 重启 ChatGPT 时会把自身环境变量传下去，带 `CODEX_HOME` 启动的 Atelier 会让重启的 ChatGPT 也指向克隆。克隆测试前要先手动退出 ChatGPT，结束后用不带 `CODEX_HOME` 的环境重新打开。
6. **孤儿收养的模型规则恢复原版（2026-12-14 用户裁定「按照 AiMaMi 来」）**：第四轮克隆实测里，孤儿线程的模型 `gpt-5.5` 不在当前官方目录，Atelier 按 `0c61aac`（2026-11-12）自加的规则拒绝收养。原版是候选模型里取第一个仍在目录内的，没有就回落目录默认模型（`orphan_model_candidates_try_fold` @`0x10050efb4`，`fix_orphan_thread_providers_with_catalog` C:4812-4852；常量「保留仍有效的官方模型」「否则回落当前官方默认模型」@`0x15209b2`/`0x15209d3`）。推理档位同理：取第一个受支持的偏好，否则模型默认档位，仍不可确认则失败（@`0x10050e110`，C:5103）。两条失败文案按二进制格式模板原样恢复：「当前原生目录没有可用的修复模型，无法接管线程 {id}；未修改任何线程」（@`0x101521d62`）、「线程 {id} 的目标模型 {model} 没有可验证的受支持推理档位，未修改任何线程」（@`0x101521cc9`）。DB 的 `model`、`reasoning_effort` 列与首末 `session_meta` 一起改写。Atelier 适配保留两处：写入的 provider 是已验证的配置官方 provider（可能是别名）；新版 Codex 的 `thread_settings_applied` 里已有的 provider、模型、档位字段同步改写，不新增字段。测试 `unknown_model_falls_back_to_the_catalog_default_like_the_original`、`no_usable_model_or_effort_refuses_with_the_original_text`、`fallback_also_reaches_the_latest_thread_settings_fields_it_already_has`。第五轮克隆实测：模型规则已按原版回落到目录默认 `gpt-6.3-astra`，但这条线程的历史是分页布局（`history_mode = "paginated"`），首行 `session_meta` 没有 `model`、`model_reasoning_effort` 两个键。原版 `patch_session_meta_line` @`0x1008b472c` 缺键时同样插入（`VacantEntry::insert_entry`），再交给 `fit_record` @`0x1008af6b4`：带 `ordinal`、`history_mode = paginated` 或 `history_base` 的记录只能填充、不能变长。所以原版遇到这类线程同样会拒绝，Atelier 报「ROUTER_HISTORY_LAYOUT_PROTECTED: native paginated history cannot grow an existing record; history preserved」，DB 与 rollout 字节均未改动，与原版一致。
