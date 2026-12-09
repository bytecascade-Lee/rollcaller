# CHANGELOG

All notable changes to this project will be documented in this file.

---

## Table of Contents

- [0.9.0](#0-9-0) — Import plan review with deleted-student restore, credential store, unified dialog system, NSIS trilingual wizard, Rust edition 2024.
- [0.8.6](#0-8-6) — Pinned manifest digests for auto-update, logger package with retention, third-party license page, updater decision rewrite.
- [0.8.5](#0-8-5) — ISO 8601 timestamps (V40 migration), export status-code fix, routing and toolchain rework.
- [0.8.4](#0-8-4) — Republish of 0.8.3 content, release job dependency fix.
- [0.8.3](#0-8-3) — Embedded migrations with pre-upgrade snapshots, CLI diagnostics, unified shutdown flow, 78% smaller frontend bundle.
- [0.8.2](#0-8-2) — Address-driven in-app routing, multi-sheet import (.xls included), updater Checking transition frame.
- [0.8.1](#0-8-1) — Automatic updates after refactoring, CLI diagnostics, idempotent dual-platform releases, log redaction, smaller binary.
- [0.8.0](#0-8-0) — Three-stage updater pipeline, manifest v2, update sessions, release toolchain split.
- [0.7.0](#0-7-0) — Plugin-based auto-update, help doc navigation, CNB mirror sync.
- [0.6.0](#0-6-0) — TTS cache simplification, quick attendance switching, always-on-top, help full-text search.
- [0.5.0](#0-5-0) — TTS frontend playback refactor, TriSwitch, custom titlebar/decorum.
- [0.4.3](#0-4-3) — Prevent-default plugin, script rename, help link fixes.
- [0.4.2](#0-4-2) — Split app/help capabilities, dialog/UI/type fixes.
- [0.4.1](#0-4-1) — Fix tauri-cli extraction path in CI.
- [0.4.0](#0-4-0) — Directory refactor, Python build toolchain, help window system, ARM64 CI.
- [0.3.0](#0-3-0) — DB-backed attendance statuses, table sorting, import wizard, Switch.
- [0.3.0-rc.2](#0-3-0-rc2) — Version sync script, VERSION env, ESLint setup.
- [0.3.0-rc.1](#0-3-0-rc1) — Attendance status migration, sorting, import wizard.
- [0.2.0](#0-2-0) — Click-outside/positioning utils, export modes/feedback, UI polish.
- [0.1.0](#0-1-0) — First stable: CSS design system, components, rollcall engine.
- [0.1.0-rc.1](#0-1-0-rc1) — Initial RC: core architecture, CRUD, import/export, SQLite, Svelte.

## 0.9.0 {#0-9-0}

### Breaking Changes

- 运行形态模型重命名：`AppMode` → `AppForm`，`Installer` → `Distribution`（新增 `Portable` 变体），`AppForm` 收敛为 `Develop` / `Production(Distribution)`；`app_mode` 命令更名 `app_form`，`AppPaths.mode`、`current_mode`、`detect_mode` 一并改为 `form` 命名。调用方改取 `.form`，`types/AppForm.ts` 与 `Installer.ts` 已删除，不再由 ts-rs 导出
- CLI 参数模型重写：`Invocation` 改为 `Command` / `Gui(Launch)` 枚举，`--` 之后一律作为更新重启转发的继承参数，`--mode` 命令退役，帮助文本由 `SPECS` 命令表生成；`parse` 收 `OsString`，非 UTF-8 参数不再 panic
- 导入契约变更：`import_excel` 入参改为 `ImportChoices`、返回 `ImportResult`，新增只读的 `plan_import`；删除 `StudentBatchCreateResult` 与 `service::student::batch_create`，落库职责迁至 `service/import` 的 classify / apply 两步
- 样式体系替换：删除 `overlay.css` 与 `popup.css`，弹窗统一 `.dialog`（新增 `dialog.css`）、锚点浮层统一 `.popover`（新增 `popover.css`）；字段改双列网格，`.field-label` 收敛为 `.field .label`，页内工作区不再复用 `.dialog`
- 更新清单新增 `pacman` 槽：`Payloads` 由八槽扩为九槽，`Kind` 新增 `PACMAN`（Linux 下扩展名 `.pkg.tar.zst`），清单 schema、`docs/schema/latest-manifest.schema.json` 与槽名一致性测试同步
- 前端日志链路替换：移除 `tauri-plugin-tracing` / `@fltsci/tauri-plugin-tracing` 与 `tracing:allow-log` 权限，改由 `logger_write` / `logger_<level>` 命令转发；`logger_set_level` 入参由字符串改为 `LogLevel` 枚举
- 后端升级至 Rust edition 2024，`repo/` 全部函数参数由 `&mut RBatisTxExecutor` 改为 `&dyn Executor`，写操作统一走 `database::tx::write`
- 发布产物契约变更：删除按命名规则反推的 `discover`，`release/assets.py::load` 只认构建期写出的 `assets/artifacts-<triple>.jsonl`，缺件或目录内有多余文件直接失败

### Added

- 新增 `credential` 模块：`SecretStore` trait（`set` / `get` / `get_required` / `delete` / `compare`）、`KeyringStore` 与 `MemoryStore` 两种实现，Windows 凭据管理器 / macOS 钥匙串 / Linux Secret Service 三后端按 `target_os` 静态分发；值以 `SecretString` 返回（析构归零、`Debug` 脱敏、常量时间比较），`CREDENTIAL_SERVICE` 以 `LazyLock<Result<..>>` 惰性打开，失败只尝试一次
- 新增本机身份标识 `state/identity.rs`：UUID v4 落盘、查询与重置命令、启动日志身份行；`bootstrap` 拆为同步 `prepare` 与异步 `init`，目录创建聚合上报
- 新增已删除学生恢复：`student_list_deleted` 命令、`deletedStudentStore`（带加载互斥）、`RestoreStudents.svelte` 与工具栏恢复入口（有已删除项才渲染），恢复后同步刷新学生与点名记录
- 新增导入预检清单体系：`enums/import.rs`（`RowAction` / `PlanRow` / `ImportPlan` / `ImportChoices` / `ImportOutcome` / `ImportResult`）、`service/import/classify.rs`（纯判定）与 `apply.rs`（单事务写入新增 / 恢复 / 覆写三类行）、前端同义镜像 `import/plan-meta.ts`
- 新增导入向导组件：`PreviewTable.svelte`（工作表预览、列映射、拖拽左侧箭头设置忽略表头行数）、`PlanTable.svelte`、选项卡式清单分类审阅、姓名分歧分组选择、需先修正行与已删除异名冲突表格
- 新增页内全屏工作区形态：导入向导改为覆盖整页的 `.workspace`（同底色、无遮罩无阴影），配合 `leaveGuard` 离开确认与 `messageStore.confirm()` 一问一答，被盖住的工具栏与表格靠 `inert` 断焦点
- 新增更新残留回收 `updater/retention.rs`：启动时清理暂存、下载碎片（30 分钟宽限）、安装包（保留当前版本与相邻版本）、备份、会话配置（30 天且永远留最新一份）、更新器 bin 与日志
- 新增 WebView2 缓存回收 `cache/retention.rs`：默认 7 天间隔、256 MiB 上限，以 `pruned` 标记记录上次清理，超限整目录删除重建，时钟回拨与标记丢失各有兜底
- 新增 `ROLLCALLER_UPDATE_SOURCE` 环境变量切换更新源（取值 `github` 时走 GitHub，其余回退 CNB），开发形态仍固定 `Local`
- 新增导出列宽估算 `export/width.rs`：按字号与全 / 半角比例估算显示宽度并统一写回，替代 `Worksheet::autofit()`（其字符宽度表把非 ASCII 一律按 8 像素计）；点名时间改用 Excel 原生日期格式，备注列启用换行
- 新增 IPC 计时 `IpcTimer`：32 个 async 命令首行挂载（早于连接池取用），Drop 记录耗时并汇总到 `CommandTiming` 注册表；新增守卫测试扫描 `cmd/*.rs`，防止新增命令漏挂
- 新增前端日志桥 `commands/console.ts`：拦截 `console.*`、参数展开为单行、超 2000 字符截断、循环引用替换、解析 JS 调用点，并注册 `error` / `unhandledrejection` 全局处理器
- 新增 `process_exit` 命令：主窗口 `CloseRequested` 阻止默认关闭改走 `finish_and_exit`，强制更新弹窗提供「退出应用」入口
- 新增 CLI 能力：`SPECS` 命令表、`Launch` 继承参数、`parse_or_exit` 统一输出入口、`--doctor` 三档自检（`Ok` / `Warn` / `Fail`，新增 WebView2 运行时版本、数据卷剩余空间、日志目录统计与 WebView2 缓存占用）、Ctrl+C / Ctrl+Break 中断接管（第二次中断直接退出）
- 新增构建态 `cfg(mode = "dev" / "prod")` 与 `config::mode`（`IS_PROD` / `MODE`），替代 `debug_assertions` 与运行期 `profile()`
- 新增数据库统一事务出口 `database::tx::write`（成功提交、失败回滚、回滚失败只记日志不覆盖原始错误）；新增 `pool::fixture` 测试夹具与测试目录 `test.json` 运行元数据
- 新增脚本域包：`licenses/`（rules / spdx / components / scan / render）与 `routing/`（nodes / handle / app / help）拆分原 `codegen/` 单文件；新增 `util/fs.write_if_changed` 按字节比对跳过无变化写入，避免 cargo dep-info 误判重编
- 新增发布脚本：`release/section.py`（章节抽取唯一实现，另含 `local_marker` / `draft_marker` 占位文本）、`release/release_body.py`（按源渲染发布页正文）、`build/artifact_manifest.py`、`release/assets.py::load`、`backfill.py`（校验 / 回填 / `-e` 发布后自检）、`outdated.py`
- 新增 CI 复合动作：`setup/{node,rust,uv,cnb}`、`platform/{linux,windows}` 与按布尔开关编排的 `setup`；`quality-gate` 与 `release` 改用复合动作
- 新增前端交互：列表刷新不再清空表格（`loadedOnce`）、空态补图标 / 标题 / 主操作、考勤格触摸反馈与变更高亮、侧栏滑动指示块、帮助树内部蓝条与折叠动画、工具栏图标分组与分隔线、表格斑马纹、编辑记录备注多行
- 新增 NSIS 三语安装向导（简体中文 / 繁体中文 / English，89 个键 + `^Name`），补齐 `languages` 配置、语言选择器与卸载删除用户数据钩子 `delete-user-data.nsh`
- 新增帮助文档：版本更新四页（检查与安装 / 自动检查 / 手动更新与回滚 / 失败处理）、命令行选项页、恢复已删除学生页
- 新增 `just` 命令：`backfill`（合并原 `backfill-versions` 与 `verify-release`）、`outdated`、`gen-code` / `gen-diff`（原 `generate` / `export`）

### Changed

- 弹窗与浮层重构：添加 / 编辑 / 删除 / 消息 / 导出 / 记录编辑等弹窗统一 `.dialog` 结构，错误与冲突提示改为字段下方内联并补 `aria-invalid` / `aria-describedby`，遮罩关闭改用 `target === currentTarget` 判定
- 更新弹窗按阶段重排：抽出阶段标题、版本迁移串与次要行，错误区改告警卡片并按检查 / 下载 / 安装区分文案，下载进度改为按钮内水位进度槽，正文成为唯一滚动容器、按钮组钉底；更新说明改按 Markdown 正文渲染并放宽弹窗宽度
- 日志：`LogLevel` 枚举（trace / debug / info / warn / error / off）统一格式器配色、策略解析与前端字面量；`webview` target 不打印 Rust 文件行，改打印 JS 调用点；debug 构建不做日志回收
- 清单与索引：`versions_index.reconcile` 以线上索引为准对齐本地（线上覆盖 `manifests` 与 `severity`，本地独有待发布占位原样保留），`write` 输出改 2 空格缩进并补末行换行
- 发布页正文按源各渲染一份：下载表格按 OS × 架构组织、直链按源拼、构建信息列出标签 / 提交 / 目标 / 更新级别 / 发布时间，开发者变更默认折叠，正文超建议长度告警、超硬上限报错
- 学生与记录列表的选择集改为按存在性派生，表头全选只作用于当前可见行；删除 / 新增 / 恢复学生后同步点名记录列表
- 依赖：`tauri` 2.12 → 2.13、`vite` 升级至 8、TypeScript 升级至 5.9、`zip` 8.6 → 9.9.0、`jiff` 0.2 → 1.0.3、`rbatis` 4.9.8 → 4.9.11、`fastapi` 0.141 → 0.165、`uvicorn` 0.52 → 0.55、`ruff` 0.17.5 → 0.17.6
- 配置：`tauri.conf.json5` → `tauri.conf.json`（移除 `config-json5` 特性），打包图标与目标下放到平台覆盖文件；`windows_subsystem` 由 `not(debug_assertions)` 改为 `mode = "prod"`
- 文件命名：`repo/` 去 `repo` 后缀、`database/` 去 `database` 前缀、`util/` 去 `util` 后缀；`components/` 下 `record-history` 与 `student-management` 移入 `app/`
- 开发库配置解析改用 `config` 库读取 `[env]` 表，替换手写字符串提取；`tauri dev` 超时档位改为不限时

### Fixed

- 修复点名页空名单越界：`students[0].name` 在「记录先返回、名单仍在加载」时取到 `undefined` 抛错，改为 currentName / 加载中 / 空名单三态分支
- 修复备注列两行截断写在 `td` 上导致表格结构塌陷；清理 `scrollbar-color` 单值与不存在的 `scrollbar-track-color`；`@keyframes spin` 移出组件 scoped style，恢复更新按钮动画
- 修复冲突决策按钮 `class:chosen` 只有引用没有样式，逐条决策后看不出选中项
- 修复删除学生后点名记录残留、新增或恢复学生后记录列表滞后：新增 `record_get_by_student_nos` 按学号回查并增量更新
- 修复导出浮层在 0 条时静默返回、`isExporting` 从未置位导致可重复触发；补「图标 + 文本」状态行与筛选后 0 条的入口守卫
- 修复 GUI 子系统下父控制台未附着：`-h` / `-v` / `--doctor` 在终端无任何输出，`rebind_stdout` 补回 `AttachConsole(ATTACH_PARENT_PROCESS)`
- 修复非 debug 构建下日志回收报告变量作用域错误导致的编译失败
- 修复 NSIS：卸载未删除真实用户数据目录（`$LOCALAPPDATA\serene\rollcaller`）、语言包双 BOM 致 makensis 报 Invalid command、缺 `languages` 配置致语言选择器不出现、`$(^Name)` 不随界面语言、publisher 由 `Serene Lee` 改回 `Serene` 以修复升级时卸载旧版本失败
- 修复 NSIS 安装参数拼装顺序：自定义开关排在 `/ARGS` 之前、`/D=` 固定命令行末尾，无继承参数时不再下发裸 `/ARGS --`（旧版会解析到 `--` 退 2）
- 修复强制更新弹窗无法关闭：`inert` 从 `.shell` 下移到侧边栏、内容区与底栏，标题栏保持可交互
- 修复更新弹窗正文滚动条反复闪烁、按钮不贴底、发布日期未格式化、「重启并更新」文案顺序
- 修复打开更新弹窗前未过离开守卫、导入工作区写成页面根的兄弟导致定位基准退化为视口
- 修复按学号查询命令使用 snake_case 参数名导致 Tauri 调用失败
- 修复测试数据库连接池用例与测试目录命名，测试数据根隔离到 `data/test/{uuid}`

### Removed

- 移除 `tauri-plugin-tracing` / `@fltsci/tauri-plugin-tracing` 依赖与 `tracing:allow-log` 权限
- 移除 `overlay.css` / `popup.css`、`codegen/third_party_licenses.py` / `routing_entries.py`、`release/release_notes.py` / `changelog.py` / `release/local.py`
- 移除 `StudentBatchCreateResult`、`service::student::batch_create`、`release/assets.py::discover`、`--mode` 命令、`types/AppForm.ts` 与 `Installer.ts`
- 移除未使用依赖 `serde_yaml`、`regex` 与 `[build-dependencies]` 中的 `jiff`

### Security

- `zip` 升级至 9.9.0（连带 `calamine` 0.39.0 与 `rust_xlsxwriter` 0.105.0），解决 GitHub 安全告警 #23 – #27
- `minimatch` 升级至 11.0.10

---

## 0.8.6 {#0-8-6}

### Added

- 新增 `updater` 顶层模块：check / download / cancel / install 编排收敛为不依赖 `AppHandle` 的纯 Rust，拆出 `model` / `decide` / `urls` / `verify` / `paths` / `state` / `remote` / `install/windows`；原 `service/update`、`state/update.rs`、`common/{entity,enums,constant}/update*` 一并迁入
- 新增清单摘要体系：`ManifestDigest` / `ManifestDigests` 与 `HistoryVersion.manifests`，按源记录 `latest-<slug>.json` 的 sha256 与 minisign 签名；`remote/manifest.rs::load` 以「能解析 + 签名成立 + 摘要逐字匹配」判定缓存可信，不符即删缓存回源，回源摘要不符时本次可用但不写缓存（`tmp + rename` 原子写）
- 新增 `verify_manifest`：清单签名 fail closed（空签名直接拒绝），sha256 由 `manifest::load` 单独比对；`release_local` 与 CI 共用 `sign_and_digest`，`develop` 清单同样签名
- 新增 `UpdateCandidate{info, severity, reason}` 与三态视图（available / downloading / downloaded）统一的候选投影，`UpdateReason` 导出到前端
- 新增清单三平台并列模型：`ManifestPlatforms{windows, macos, linux}` 与 `ManifestArches::get(arch)`，`Payloads` 补齐 msi / dmg / rpm / deb / appimage 槽位，槽名与 `AppMode::slug()`、发布端 `Kind.key` 对齐
- 新增 `logger` 包：`logger.rs`（装配与装配顺序）、`format.rs`（行格式）、`retention.rs`（空文件 / 超龄 / 超量回收）、`policy.rs`（`LogLevel` + `LoggerPolicy`）；文件层改用 `reload::Layer`，新增 `logger_set_level` 命令支持运行期切换
- 新增 IPC 错误出口 `cmd::ipc_err`（记 ERROR 并展开 anyhow 的 `Caused by` 链）与 `cmd::ipc_refuse`（入口拒绝记 WARN），命令层不再自行 `e.to_string()`
- 新增启动身份行（版本 / 形态 / 目标三元组 / 构建短哈希）与 `shutdown_hooks` 的退出起止日志
- 新增第三方许可证清单生成器 `codegen/third_party_licenses.py`：数据源为 `cargo licenses`（`cargo metadata --offline --locked --filter-platform`）与 `pnpm licenses list --prod --json`，含 SPDX 表达式解析、许可正文特征识别与 `LICENSE_OVERRIDES` 兜底，产出 `resources/help/third-party-licenses/third-party-licenses-zh-CN.md`
- 新增帮助窗口「第三方许可证」页与对应 `entries.generated.ts` 路由（许可类型汇总 + 各许可锚点）
- 新增发布工具：`release/fetch.py`、`release/audit.py`（逐源逐版本核对索引 / 摘要 / 签名 / 版本 / severity / 产物 HEAD 200）、`release/backfill.py`（按线上清单字节回填摘要）、`verify_release.py` 与 `backfill_versions.py` 两个入口，以及 `just verify-release` / `backfill-versions` / `generate` / `serve`
- 新增本地更新源独立服务 `scripts/serve.py` + `serve/` 包（FastAPI、产物限速、首页自检、`/-/releases/` 兼容路径），`just serve` 可单独起停，`release_local` 只写清单与索引
- 新增 `common/constant/updater.py` 契约常量（`DEVELOP_HOST` / `DEVELOP_PORT` / `DEVELOP_BASE` / `VERSIONS_INDEX_FILENAME`）与 `Manifest.name(source)`，发布端与本地服务共用一份
- 新增脚本基座：`cli/tool.py` 的 `Tool` 描述符与 `Timeout` 四档（QUERY / NORMAL / NETWORK / EXTENDED）、`setup/expectation.py` 的 `Expectation` + `Relation`、`scripts/format.py`、`scripts/generate.py`；`check.py` 增加脚本入口 / 格式 / lint / 类型四步
- 新增 `cargo.lock()`（`cargo update --workspace --offline`）并与 `version_files.sync` 联动，改写版本号后立即刷新锁文件
- 前端新增更新三件套：`UpdaterButton`（标题栏图标）、`UpdaterDialog`（挂 shell 根）、`UpdateUiStore`（只有 `open`，不镜像后端阶段），以及纯函数 `utils/updateOpen.ts::shouldAutoOpen` / `isForced`
- 依赖新增 `ruff` / `basedpyright`（`dependency-groups.dev`）与 `pnpm-workspace.yaml` 的 `minimatch ^11.0.8` override

### Changed

- 更新判定重写为 `decide = verdict(版本 × 策略) + fuse(severity)`：通道与方向是硬门禁（critical 不能推预发布、不能降级），severity 只解 `Disabled`（critical → `Force`）与 `BelowFloor`（important → `Exempt`，critical → `Force`），本来能过的一律 `Newer`；`NumericChange` 增 `Identical`
- 更新命令改用 `State<'_, UpdaterState>` 注入，`cmd::update` 重命名为 `cmd::updater` 并给命令加 `updater_` 前缀，前端 `commands/update.ts` 迁为 `updater.ts`
- 清单签名口径统一为「签名必填」：删除 `UpdateSource::requires_manifest_signature` 与 `load` 的 `require_signature`，本地联调源不再豁免
- 发布链路调整：清单落盘后签名 + 算摘要，摘要经 `merge` 写入索引 `manifests`，上传顺序固定为「产物 → 当前平台清单 → 版本索引」；`release_ci` 剔除高于本次版本的未发布条目并告警
- 打 tag 闸门收紧：目标版本必须在 `resources/update/versions.json` 标定 severity，且所有更早版本的 GitHub 与 CNB 摘要 + 签名齐全，否则直接失败并指向 `just backfill-versions`
- CNB 发布路径统一带 `/-` 段（产物、清单、索引三条路径），与客户端 `CNB_REPO` 常量一致
- 清单 schema、`docs/schema/latest-manifest.schema.json` 与架构文档同步到三平台 / 八槽；`Kind.MSI` 扩展名由 `.exe` 改为 `.msi`
- 日志模块从 `config` 迁到 crate 根；遥测 JSON 层改为 `cfg(any())` 默认不编译、`telemetry` feature 才挂载；正常业务分支与缓存命中降为 debug 并改用结构化字段
- `service/` 下文件名去掉 `_service` 后缀；`updater/download.rs` 的 `ready` 等条目移到 `mod tests` 之前
- 脚本 CLI 收敛为 `format` / `lint` / `typecheck` / `test` 四动词，`cwd` 只保留在 `Tool` 描述符上，`cargo.check` 与 `_version` 模块删除，`uv.lock` 失败改为向上抛出
- `MarkdownView`：只对显式标注且已注册的语言高亮，代码块强制软换行，表格改 `width: auto` 且表头不折行，标题统一垂直节奏并补 h5 / h6
- 依赖：移除 `@quantco/pnpm-licenses`（能力由 pnpm 12 内置 `pnpm licenses list --json` 覆盖），`minimatch` 统一抬到 `^11.0.8`（GHSA-c859）

### Fixed

- 修复 CNB 更新链接缺失 `/-/` 路径段：`asset_url` / `versions_index_url` / `manifest_url` 拼出的直链此前指向不存在的地址，客户端补回归用例，`audit.py` 对 CNB 直链强制校验 `/-/releases/`
- 修复版本索引漏记 0.8.5
- 修复考勤状态更新开启事务后漏 `tx.commit()`，导致改动不落库
- 修复历史记录导出查询后漏 `tx.commit()`，事务不结束会一直占用连接
- 修复点名空名单时索引越界 panic：改用 `IndexedRandom::choose` 并返回带上下文的错误
- 修复「内容合法但事实错误的旧清单缓存无法被覆盖上传纠正」：缓存可信判定下沉到 `manifest::load`，摘要不符即回源自愈
- 修复 basedpyright 门禁把 warning 计进退出码（recommended 下 `failOnWarnings = true`，且 `GITHUB_ACTIONS` 环境会让 `--level` 完全失效）：改为读 `--outputjson` 的 `summary.errorCount`
- 修复第三方许可证锚点含 `.` 导致前端无法定位（`apache-2.0` → `apache-20` 等），新增 `_normalize_anchor`
- 修复 `git commit` 的 `env` 按替换语义覆盖 `os.environ`、丢失 `HOME` 等用户环境的问题
- 修复版本号改写后 `Cargo.lock` 过期，使 `cargo metadata --locked` 在代码生成第一步即失败
- 修复未标注语言的代码围栏被 `highlightAuto` 误染成关键字（许可证正文尤甚）

### Removed

- 移除 `config/app_config.rs` 与 `util/yaml_flatten_utils.rs`（未接入实际调用）及 `util/target_utils.rs`
- 移除 `cli/just` 模块与 setup 体检中的 just 项（`CLI_ERRORS` / `REQUIREMENTS`）
- 移除 `release/serve.py`，职责并入 `scripts/serve.py` 与 `serve/` 包
- 移除 `scripts/tool/sitecustomize.py`，模板迁到 `scripts/setup/template/sitecustomize.py`

---

## 0.8.5 {#0-8-5}

### Added

- 新增 V40 迁移 `V40__convert-timestamp-columns-to-iso8601.sql`：重建 `students`、`records`、`attendance_status_definition` 三表，时间列由毫秒整数改为 ISO 8601 文本；同步重建 `idx_student_no`、`idx_student_name`、`idx_roll_call_at`、`idx_session_id` 与三个 update 触发器，默认值改用 `strftime` 生成，换算用 `col / 1000.0` 避免整数除法丢毫秒
- 新增迁移账本时间戳的原地改写：`Kind::IntegerStamp` 就地改写 `migrated_at`，`Kind::Legacy` 整表搬入后删旧表，两条路径收敛为同一形状，账本仍禁加列
- 新增 `util/time_utils.rs` 的 `ISO8601` 格式化器（`Display` + `{:.3}`）：`current_iso_8601` 与序列化路径同源，非 UTC 输入经 `Timestamp` 归一为 UTC
- 新增日志 `LogFormat`（`FormatEvent`）：时间戳 ISO 8601、级别输出全称并按级别着色、只写线程名、`target` 截到 crate 段、路径统一正斜杠并裁掉 registry 前缀；控制台与文件层共用
- 新增安装形态 `Installer`（NSIS / MSI / DMG / RPM / DEB / AppImage）与 `AppMode::Install(Installer)`；`Payloads::get` 按形态取产物槽位，缺槽位视为无更新、不回退到 `nsis`
- 新增路由 `nav` 单例与 `Domain` 接口：`app` / `help` 两域各自实现落地，两个窗口根组件改为向 `nav` 安装域；`WindowKind` 收敛窗口种类
- 新增帮助窗口载荷 `HelpPayload` / `HelpOverlayPayload` 与 `readSearch`（宽进窄出）：搜索浮层支持预填，`helpNavigate.openSearch` 走门面直调而不进地址空间
- 新增 `findAnchor`（按 `data-anchor` 查触发元素）与 `POPUP_CENTERED`（查不到触发元素时居中），弹窗锚点不再逐层传 props
- 路由生成物拆分为 `routing/app/entries.generated.ts` 与 `routing/help/entries.generated.ts`，各自只带本域入口与载荷类型
- 新增 `scripts/check.py` 静态检查入口与 `Action.CHECK` 档位（`cargo fmt --check` → `format:check` → `lint` → `svelte-check` → `cargo check`）；`just check` 与 CI 走同一条命令
- 新增前端工具链：Prettier（`pnpm format` / `format:check`）、ESLint（`pnpm lint`，只管语义）、Vitest（`pnpm test`）
- 新增 `git.diff_names` / `git.untracked_names` 与 `codegen.ensure_committed`；`bump.py` 打 tag 前重跑生成器，生成物与 HEAD 不一致即拒绝
- 归档 Actions 日志时抹掉 ANSI 转义（`download_actions_logs.py`），CI 侧改用 `FORCE_COLOR=1`，网页端保留配色

### Changed

- 时间跨边界统一为规范 ISO 8601 串（UTC、恒三位小数、`Z` 后缀）：数据库 TEXT 列、IPC、CLI 输出、日志、更新清单一致；Excel 导出是唯一的本地时区例外（`%Y-%m-%dT%H:%M:%S%.3f%:z`）
- 实体时间字段的 serde 适配器改为 `#[serde(with = "...")]` 模块，消除 ts-rs 的未知键告警；对应 ts 类型由 `number` 改为 `string`
- 前端时间列排序由 `localeCompare` 改为 ISO 串字典序；`DateTimeUtils.format` 接受 `string | number`，非法日期返回 `-`
- 迁移改为整批单事务：`foreign_keys` 在事务外关闭、提交或回滚后恢复，并以 `foreign_key_check` 做最终校验（`defer_foreign_keys` 覆盖不了 `DROP TABLE` 重建的中间态）
- 数据库快照保留按构建模式分档：发布版保留最近 `KEEP`（3）份，开发模式不清理任何备份
- 更新域目录名改用 `AppMode::slug()`；`launch` 仅对 `Install(NSIS)` 生效，其余形态返回可重试的 `Error(Install)`；检查源分派改为 `Portable | Install(_)` 都走 CNB
- 发布链路：GitHub 与 CNB 各自只上传面向自己的清单，二进制与版本索引仍两边都传；CNB 各接口补齐 not-found errcode 判定
- 路由：地址解析收敛为单次 `parseAction`、载荷按入口声明收窄、`appNavigate` 由 class 改为冻结的命名空间、`HelpAddress.HOST` 收窄为 `WindowKind`
- 脚本：`cargo` 封装的测试与检查固定目标与参数（`--locked --target <triple>`，clippy 固定 `--all-targets -- -D clippy::all`）；生成物路径统一取自 `common.constant.paths`
- CI：quality-gate 与 release 的 rust-cache `shared-key` 拆为 `cargo-test` / `cargo-release`（原键相同，release 产物永远进不了缓存）；Python 解释器固定为 3.15.1
- 依赖：`zip` 8.6.0 → 9.0.5

### Fixed

- 修复历史记录导出的出勤状态整体错位：`0` 为回滚、`1`–`5` 依次为缺勤 / 出勤 / 迟到 / 早退 / 请假（此前整体后移一位，缺勤会导出成「出勤」，请假落到「未知」）
- 修复导出 Excel 的点名时间格式：固定为 `%Y-%m-%dT%H:%M:%S%.3f%:z`，三位毫秒并保留时区偏移
- 修复创建记录时 `rollcall_at` 写入毫秒数的问题：改用 `new Date().toISOString()`，与后端实体的字符串类型对齐
- 修复 V40 迁移在外键开启时因 `DROP TABLE` 失败：改为事务外关闭 `PRAGMA foreign_keys`
- 修复 `test.py` 向 `ensure_committed` 传入单个 `Path` 导致的 `TypeError`
- 修复 CNB `releases get-release-by-tag` 把 HTTP 404 直接当失败抛出、未被识别为「不存在」的问题：`NOT_FOUND_ERROR_CODES` 补入 404（`git get-tag` 仍靠业务码 2004002），v0.8.4 的发布即卡在此处
- 修复 `vite.config.ts` 导出函数导致 `vitest.config.ts` 无法用 `mergeConfig` 合并：改为导出对象

### Removed

- 移除 `codegen/ts_rs.py`：ts-rs 导出改由 `cargo test` 的 lib 测试触发，不再需要独立模块与 `bump.py` 的调用
- 移除 `WindowRouter` / `router` 模块与 `commands/windows.ts`（由 `nav` 单例与 `appNavigate.enter` 取代）
- 移除拆分前的单份 `routing/entries.generated.ts`，以及迁移到 `routing/help/` 后的 `utils/helpAddress.ts`
- 移除裸 node 测试（`tests/*.test.mjs`）与别名解析钩子 `tests/_alias-resolver.mjs` / `_register-alias.mjs`
- 移除毫秒整数时间戳的 serde 适配器（`deserialize_timestamp_from_millisecond_i64` 及其可选版本）

---

## 0.8.4 {#0-8-4}

> 发布内容与 0.8.3 相同；0.8.3 因发布流水线缺陷未能对外发布，见其章节标注。

### Fixed

- 修复 `release` job 只声明 `needs: build` 导致 `needs.prepare.outputs.version` 解析为空串、`release.py -v ""` 在入口即失败的问题：`needs` 改为 `[prepare, build]`

---

## 0.8.3 {#0-8-3}

> **未发布（CI 构建失败）**：`prepare` 与两个 `build` 均成功，`release` 在 `release.py` 入口因版本号为空而失败，未创建任何 Release、清单或版本索引。

### Added

- 新增数据库迁移前快照 `backend/src/database/migration/snapshot.rs`：`VACUUM INTO` 生成 `<stem>-bak-<uuid8>.db`，同类快照只保留最近 3 份（`KEEP = 3`）
- 新增 `--doctor` 自检命令与 `--json` 输出：自检项为 `data/`、`logs/` 可写探针、数据库文件、WebView2 目录；`--json` 与人类视图的键名由单测锁定（`backend/src/cli/doctor.rs`）
- 新增 CLI 输出契约：stdout 只放数据、stderr 只放诊断，单值命令输出裸值、多字段命令输出对齐的 `key : value`，退出码 `0 / 2 / 1`
- CLI 解析改为「先确认整条命令合法再执行」：命令互斥、未知 `-*` 退 2、`-h` 优先、非 `-` 开头的参数继续忽略（`backend/src/cli/args.rs`）
- 新增控制台通道模块 `backend/src/console.rs`：`Attached` / `Redirected` / `Detached` 三态判定、`CONOUT$` 句柄重绑、`SetConsoleCtrlHandler` 接管 `CTRL_C_EVENT`
- 新增 `ROLLCALLER_ATTACH_CONSOLE_ON_WIN32` 开关：常规启动默认不接管终端，CLI 场景经 `attach_for_cli()` 无条件附着
- 新增 `shutdown_hooks::finish_and_exit(code)` 作为进程唯一退出出口：钩子独立 spawn、panic 隔离、2 秒看门狗、退出开始后注册只告警
- `AppInfo` 新增 `target` 字段，由 `build.rs` 把 cargo 的 `TARGET` 转为 `cargo:rustc-env`
- 帮助窗口外部链接白名单改为通配：仓库任意子页、CNB 镜像、依赖项目站点、WebView2 下载页
- 帮助窗口加载 `README.md` 时剥离 `help:hide` ~ `help:show` 区块（`cmd/help.rs::strip_github_only`）
- NSIS 安装包新增卸载器图标 `backend/icons/uninstall.ico`

### Changed

- 迁移脚本改由 `include_str!` 编进二进制，运行期不再读 `resources/database/`；账本收敛为 `database_migration_history(version, migrated_at)`，旧 9 列表在事务内重建（校验搬迁行数后删旧表）
- 迁移执行改为整批单事务 + `PRAGMA defer_foreign_keys`，已发布脚本改由编译期金标哈希测试冻结
- 运行形态改由 `tauri::utils::platform::bundle_type()` 判定（debug → `Develop`，`None` → `Portable`，其余 → `Install`），`portable.mode` 退役
- 构建元数据改由 `backend/gen/build/build_info.json` 承载，`build_info.rs` 不再生成
- 更新器引入 `MIN_UPDATER_VERSION = 0.3.0`：读不出版本或低于下限一律 fail closed，本地过旧的更新器会被删除重下
- `spawn_updater` 将 stdout / stderr 重定向到 `<log_file>.stderr.log`，stdin 置 null
- `tauri.conf.json5` 的 `bundle.resources` 收窄为 `help/`、`README.md`、`LICENSE`、`CHANGELOG.md`、`RELEASE_NOTES.md`
- `MarkdownView` 改用 `highlight.js/lib/core` 且仅注册 bash：前端 dist 1228.2 KB → 273.3 KB（-77.75%），gzip 405.9 KB → 101.0 KB
- 页脚平台信息改为展示 `APP_INFO.target` 完整三元组
- `scripts/` 重构为「根层入口 + `cli` 门面 + 域包」：`process.py` 成为唯一 `subprocess.run` 站点，`build.py` / `release.py` 收敛为两入口，`setup/` 按域拆分；新增 `just setup` / `just doctor`

### Fixed

- 修复日志构建失败时 panic：文件层 / 遥测层建不出来时降级为仅控制台输出
- 修复 Ctrl+C 由内核直接结算（`0xC000013A`）导致清理钩子不执行的问题
- 修复 `$props<T>()` 在 svelte-check 4.7.7+ 静默失效
- 修复便携版打包仍携带已不再分发的 `database/` 目录
- 修复 `tauri dev` 追加透传参数时多插空格
- 修复 `.editorconfig` 中 Windows 脚本段的 glob 语法

### Removed

- 移除 `resources/database/migrations/V10__update-v1-description.sql`
- 移除运行期迁移 checksum 校验，改由编译期金标哈希锁定
- 移除 `portable.mode` 标记文件与 `develop/config.key`
- 移除 `AppConfig` 全部单元测试并标注即将废弃

---

## 0.8.2 {#0-8-2}

### Added

- 新增地址驱动的应用内路由体系 `frontend/src/lib/routing/`：`address`（地址值与解析）、`router`（窗口路由工厂）、`windowRouter`（窗口级单例）、`registry`（落点注册表）、`entries`（入口链与地址解释）、`appNavigate`（app 域唯一翻译者）、`helpNavigate`（帮助域栈与落点）
- 新增后端跨窗口投递链路：`state/nav.rs` 单槽待取载荷（last-wins）、`cmd/nav.rs` 的 `nav_open` / `nav_take_pending`（唤醒事件不带载荷，载荷只走一条通路）、`windows::open_by_host` 按窗口名分发建窗与唤前台
- 新增 `resources/app/meta.json`（节点树 + `parentId`）与 `scripts/generate_routing_entries.py`：由路由表同时派生 app 与 help 两域，产出 `entries.generated.ts`（`AppEntry` 句柄表、`APP_ENTRY_PARENT`、`HelpEntry` 深链），支持 `--check` 校验生成物
- 新增导入向导的多工作表支持：`SheetPreview`（`name` / `rows` / `total_rows` / `total_columns`）取代 `ImportPreviewData`，`preview_excel` 一次返回全部工作表，`import_excel` 改按工作表名 + 学号列 / 姓名列索引导入
- 新增 `frontend/tests/routing.test.mjs` 与 Node 侧别名解析钩子（`tests/_alias-resolver.mjs` / `_register-alias.mjs`）：直接运行生产 TS 源码，覆盖地址原语、入口链、注册表与生成物一致性；`pnpm test` 取代原 `test:help`
- 新增 Dependabot 配置与安全更新 PR 的自动重定基线链路：`dependabot.yaml`、`dependabot-pr-signal.yaml`、`dependabot-security-pr-retarget.yaml`
- 新增 `docs/architect/导航架构-地址驱动的全局跳转体系.md`

### Changed

- 帮助文档锚点与全局弹窗机制整体替换：标题行尾内联锚点声明 + `headingIdPlugin` + `HelpAddress` 统一地址类型；叠加层注册表由全局 `popupController` 改为按页面/窗口的 `EntryRegistry`，名字由手写联合类型改为常量数组派生并与 `meta.json` 断言一致；浮层可见性收敛为「是当前地址链链尾」不变量
- 导入解析改用 `calamine::open_workbook_auto`（`Sheets`），按扩展名分派 xls / xlsx / xlsb / ods，`.xls` 由「无法打开」变为真实支持；预览行数收敛为 `import_service::PREVIEW_ROWS` 常量
- 更新管线补上进入 `Checking` 的状态迁移帧：`service/update.rs::check` 新增 `on_view` 注入，`cmd/update.rs` 注入广播回调，与 `download` 的注入方式一致
- 学生与记录列表的选择集改为按存在性派生（`liveSelected`）：表头全选只作用于当前可见行，删除后勾选态不再残留；删除学生弹窗改为展示待删学生的姓名与学号并支持展开详情
- `sync-mirrors.yaml` 的 `push.branches` 排除 `dependabot/**`
- `release.yaml` 的 validate 阶段新增 `publish_ci.py --check-notes`：复用发布时同一套抽章节入口，提前校验发布说明存在、唯一且非空，避免构建数十分钟后才发现

### Fixed

- 修复更新器自动弹窗不区分失败阶段的问题：`Updater.svelte` 的自动弹窗新增失败阶段判断，检查失败不再自动弹窗
- 修复发布说明抽取把章节末尾的 `---` 分隔线一并带出的问题（`publish_ci.py::extract_release_notes`）：该行会同时进 Release 正文与更新清单 `notes`，在应用内更新弹窗里渲染出一条多余横线
- 修复发布说明抽取在章节重复时静默取第一个的隐患：同名标题与空章节改为直接失败，并在报错中列出命中的标题行

### Removed

- 移除 `popupController` / `PopupName` / 全局 `overlayNames`、`appNav.ts`、手写 `HelpEntries`、`helpAnnotations.ts` / `helpLinks.ts` 与 `tests/help-address.test.mjs`

---

## 0.8.1 {#0-8-1}

### Added

- 新增 `backend/src/cli.rs` CLI 参数处理模块：
    - `handle_cli_args` 识别 `-v/--version`、`--build-info`、`--app-paths`、`--mode`，命中即打印并 `exit(0)`，不进入 Tauri 运行时；多参数共存取第一个命中
    - 新增 `attach_parent_console`，经 `AttachConsole(ATTACH_PARENT_PROCESS)` 附着父进程控制台，解决 GUI 子系统下输出不可见的问题
    - `app_paths` 新增 `paths()` 返回 `AppPaths` 快照引用，`AppPaths` 改为 pub 并派生 `Serialize`；`main` 在进入 Tauri 运行时前调用
- 新增 `scripts/common/cnb.py` CNB CLI 封装模块：node 直调 cli 入口规避 Windows `.cmd` shim 问题、`cnb_json` 剥离响应信封并将 errcode 转 `CnbApiError`、tag 探测/创建、Release 创建/更新、附件三步上传，异常层级与 git.py / gh.py 约定一致
- `scripts/common/gh.py` 新增发布链路封装：`ref_commit_sha` / `create_tag` / `release_exists` / `create_release` / `edit_release` / `upload_release_assets` 统一走 REST API，`gh` / `gh_bytes` 支持 `log_command` 关闭命令级日志

### Changed

- 发布流程显式创建双端 tag：新增 `ensure_github_tag`（已存在时校验指向一致）与 `ensure_cnb_tag`（先给 sync-mirrors 等待窗口，超时改由 CNB API `create-tag` 创建并复核）；两端 tag 均以 `GITHUB_SHA` 为权威目标
- `publish_github` / `publish_cnb` 改为先探测再 edit + 覆盖上传，发布重跑幂等；`publish_cnb` 移除 `--target-commitish`，常量 `CNB_TAG_SYNC_TIMEOUT` 拆分为 `MIRROR_WAIT_TIMEOUT` / `TAG_CONFIRM_TIMEOUT` / `TAG_POLL_INTERVAL`
- 发布脚本改用 `common.gh` / `common.cnb` 封装模块，移除内联的 `run_cli` / `run_cnb` / `cnb_json` / `cnb_tag_exists` / `upload_cnb_asset` 等函数；`run_cli` 新增 `tolerate_failure` 供探测类调用
- `common/logger.py` 新增 `redact()`，`log()` 出口统一脱敏（密钥环境变量值、URL 内嵌凭据、敏感查询参数、`*TOKEN=*` 赋值样式）；`cnb.py` 错误消息经 `_safe_payload` 不再携带预签名地址
- `gh.create_release` / `edit_release` 支持 `prerelease` 参数，`publish_github` 按 `version.is_prerelease` 标记，与 CNB `make_latest=false` 语义对齐
- `git` 函数新增命令级日志，与 gh.py / cnb.py 约定一致
- 新增 `[profile.release]` 配置（codegen-units=1、lto=true、opt-level="s"、strip=true），后端二进制体积减少约 38.4%；windows-sys 新增 `Win32_System_Console` feature

### Fixed

- 修复 workflow_dispatch 发布时 CNB tag 永不同步导致镜像等待 300s 超时的问题：GITHUB_TOKEN 创建的 tag 不产生 push 事件、不唤起 sync-mirrors，改由发布流程显式 ensure tag

---

## 0.8.0 {#0-8-0}

### Breaking Changes

- 重构应用更新为三段式管线（检查 → 下载 → 安装），移除 `tauri-plugin-updater` 与 `tauri-plugin-process` 的依赖、插件注册、权限声明及前端 `@tauri-apps/plugin-*` 依赖，更新流程不再依赖官方插件
- 更新命令契约变更：`download_and_install_update` 拆分为 `download` 与 `install`，新增 `cancel`，命令统一返回裁剪视图 `UpdateView`；广播事件改为 `rollcaller://update/view`，下载进度独立为 `rollcaller://update/download`
- 更新清单仅支持 v2 格式，删除 v1 字段与双写兼容，结构固定为 `platforms.windows.{x86_64,arm64}.{nsis,portable,develop}`
- 移除 `force` 字段与降级（downgrade）支持，`severity = critical` 即强制更新；更新策略由 `UpdatePolicy` 七档枚举改为「幅度门槛 × 更新通道」二维模型
- 关闭 `bundle.createUpdaterArtifacts`，`.sig` 不再由 tauri bundler 构建期生成，改由构建脚本统一签名
- 发布工具链拆分：`release_local.py` → `build_local.py` + `publish_local.py`，`release_ci.py` / `publish.py` → `build_ci.py` + `publish_ci.py`，删除旧一体化入口

### Added

- 新增更新域公共层：
  - `common/enums/update.rs`：`UpdateSource` / `UpdateLevel` / `UpdateChannel` / `Severity` / `UpdateDecision` / `UpdateKind` / `UpdateView` / `UpdateStatus` / `UpdateError`
  - `common/entity/update.rs`：`UpdateManifest` / `Artifact` / `Payloads` / `Policy` / `HistoryVersion` / `UpdateInfo` / `FoundUpdate` / `DownloadProgress`
  - `common/constant/update.rs`：收敛全部发布端点、默认策略、起始版本与 `__VERSION__` 占位符常量；`common/constant/secrets.rs` 内嵌更新公钥
  - `common/enums/sys.rs` 新增强类型平台枚举 `OS` / `Arch`，`common/constant/sys.rs` 集中平台键与编译期约束
- 新增更新服务层 `service/update/`：`check`（版本索引扫描择优 + 指定版本清单缓存 + 一致性复判）、`version`（幅度门槛 × 更新通道决策）、`verify`（sha256 + minisign）、`download`（`.part` 落盘 → 校验 → 重命名）、`install`（`launch` 分派 + `finish_and_exit` 统一收尾）、`paths`（更新域路径统一派生，含 `manifest` / `part` / `package` / `zip_staging` / `updater_config` / `backup`）
- 新增安装器实现 `service/update/install/`：`nsis`（`ShellExecuteW` + `/UPDATE /R /ARGS`）、`portable`（Go updater 编排）、`develop`（开发版直更）、`common`（`find_updater` / `extract_zip` / `spawn_updater` / `ensure_updater`）
- 新增 `cmd/update.rs` 五个命令 `check` / `download` / `cancel` / `install` / `state`，并支持 view 迁移帧与 download 进度窄帧双通道广播
- 新增 `state/update.rs`：`UpdaterState` 持 `UpdateSession` 权威会话与 `DownloadSlot`（进度/总量/取消三原子槽）
- 新增 `shutdown_hooks` 退出前清理钩子注册表，安装前统一执行数据库连接池关闭
- 新增前端更新模块：`commands/update.ts`、`stores/UpdateStore.svelte.ts`，`Updater.svelte` 改为后端裁剪视图驱动；ts-rs 导出 `UpdateView` / `UpdateStatus` / `UpdateError` / `UpdateInfo` / `Severity` / `OS` / `Arch` / `DownloadProgress` 等类型
- 新增发布脚本公共模块 `scripts/common/`：`manifest`（v2 清单构造与签名读取）、`versions_index`（索引读写与产物目录择优）、`signer`（签名环境校验与产物签名）、`gh`（GitHub CLI 封装），以及 `builder` / `packager` / `targets` / `update_version` / `version` / `git` / `logger`
- 新增脚本：`build_local.py`、`publish_local.py`、`build_ci.py`、`publish_ci.py`、`local_update_source_server.py`（原 `serve_local.py`，新增 `--rate` 产物直链限速）、`download_ci_logs.py`
- 新增 `resources/update/versions.json` 版本索引（发布期 severity 标定的唯一数据源）与维护脚本 `update_versions_index.py`；新增 `tag_release.py` 打 tag 前置校验脚本
- 新增 `latest-v2.json` 清单模板与 `docs/schema/latest-manifest.schema.json`，固化「签名必填、四字段齐备、禁止未知字段」约定
- 新增 `docs/architect/自动更新架构-三段式管线与发布链路.md` 与 `docs/architect/自动更新跨平台扩展-MacOS与Linux.md`
- 新增 `util/target_utils`（架构名映射）、`util/path_utils`（`to_slash` / `current_exe_clean`）、`Base64Ext` 编解码扩展、可选时间戳的 ISO 8601 序列化助手
- 新增 `state/http_client.rs` 命名客户端注册表，内置 `default`（30s 整体超时）与 `download`（无整体超时 + 读空闲超时）两个实例

### Changed

- 更新状态由「最近一次检查结果」升级为「单次更新会话」`UpdateSession`：`artifact` 凭据入会话，产物路径按凭据经 `paths` 现推、以磁盘为唯一事实源
- 下载落盘改为 `temp/downloads/{uuid}.part` → 校验 → 重命名至 `temp/update/packages/<文件名>`，磁盘上不出现未验证的正式产物；新增就绪产物探测，命中即跳过重复下载但**不跳过验签**
- 下载进度改为「迁移帧 + 进度窄帧」双通道广播，进度热路径每 chunk 只写原子槽、不碰会话锁，达节流阈值后读快照发帧
- 更新检查改为「每次拉取版本索引 → 在 `(current, latest]` 区间倒序择优 → 按目标版本拉取清单（缓存优先）→ 以清单字段一致性复判」
- 版本决策重构为「幅度门槛（Patch / Minor / Major）× 更新通道（Stable / Prerelease）」二维模型，`UpdateLevel::Never` 取代 `Option` 的 `None`；预发布支持通道内递进与逃逸两条免门槛路径；`normal` / `important` 豁免幅度门槛，`critical` 在关闭更新时仍穿透
- `AppMode::Develop` 的载荷与安装路径独立（新增 `develop` 载荷槽与 `install_develop`），不再与 `Install` 混用 NSIS
- 构建信息生成移除 `VERSION` 环境变量与 `cargo:rustc-env`，`app_info` 的 `os` / `arch` 由字符串改为强类型平台枚举，底部栏展示 `{os}-{arch}`
- 签名流程改为两阶段：先打包并重命名为最终产物名，再统一调用 `tauri signer sign` 逐个签名，确保签名绑定最终字节
- `find_updater` 改为执行 `updater.exe -v` 解析实际版本并清理无效与旧版本更新器，仅保留最高版本；`ensure_updater` 移至 `install/common`
- Go updater 配置升级至 `version: 3`（`wait.pids`、`runtime.log.file` + `runtime.log.level.*`），便携版显式指定 `update.backup.location` 并关闭 `cleanupOnSuccess`，开发版保持不备份不回滚
- 本地联调数据源由环境变量切换改为编译期 `UpdateSource::Local` 常量组，清单命名为 `latest-develop.json`；本地服务路由与后端端点常量同构，缺文件即报错退出
- 测试构建将用户数据根隔离至 `data/test/{uuid}`，互操作测试改用捆绑的 tauri CLI
- 依赖调整：新增 `semver`（启用 serde）、`regex`、`uuid`、`minisign-verify`、`windows-sys`，测试新增 `tiny_http` / `minisign`；`zip` 4 → 8.6、`rust_xlsxwriter` 0.98 → 0.99；移除 `infer`、`tempfile`、`tauri-plugin-updater`、`tauri-plugin-process`
- uv 依赖源切换为清华镜像

### Fixed

- 修复 develop 直更新实例继承 updater 控制台、IDE 关闭控制台时以 `0xC000013A` 静默退出的问题（`stayAlive` 由 -1 改为 0，分离式启动）
- 修复 develop 直更写入 `rollcaller.exe` 时因 IDE 映射持有导致 `os error 32` 失败的问题，改用独立产物文件名 `rollcaller-update-from-develop.exe`
- 修复 `tag_release.py` 分支校验条件恒真导致无法打 tag，以及版本索引按对象包裹解析与裸数组不兼容的问题
- 修复 `service/update.rs::check` 结尾 `unwrap` 的潜在 panic 点
- 修复 `verify_signature` 中公钥/签名 base64 解码错误无法经 `?` 传播的编译失败，并补齐解码失败诊断信息
- 修复 `download` 入口对产物文件名 `unwrap` 的 panic 风险
- 修复写入安装会话配置前父目录未创建导致 `fs::write` 失败
- 修复 `get_artifact` 在 Develop 模式下取不到安装产物
- 修复 ARM64 条件编译标识误用 `arm64`（应为 `aarch64`）导致平台常量不生效
- 修复 `find_updater` 目录遍历逻辑错误导致扫描失败
- 修复更新器清单解析多余的 `data` 层级
- 修复本地 `versions.json` 混入未发布版本，以及清单 `signature` 被二次 base64 编码
- 修复 TTS 服务未适配重构后 HTTP 客户端取用 API 的编译失败

### Removed

- 移除 `updater/` 模块（`manifest` / `installer` / `state` / `commands` / `check` / `version_policy` / `verify` / `download`）与 `service/update_service.rs`，职责分别上收至 `common` 公共层与 `service/update` 服务层
- 移除 `tauri-plugin-updater` / `tauri-plugin-process` 依赖、插件初始化、`updater:default` / `process:default` 权限与 `desktop-capability.json`
- 移除更新清单 v1 格式与双写兼容、`force` 字段、降级支持
- 移除 `bundle.createUpdaterArtifacts` 与 tauri bundler 构建期签名
- 移除旧发布入口 `release_ci.py` / `publish.py`
- 移除未使用的 `infer` / `tempfile` 依赖

### Security

- 更新产物校验收紧为签名必填（fail closed）：`verify_artifact` / `verify_artifact_path` 对空或仅空白签名一律拒绝，不再回退为仅校验 sha256；仅需完整性校验的调用方（Go 更新器）改走独立的 `verify_sha256`
- 发布侧同步收紧：签名文件缺失或为空即构建失败，不产出无签名清单

---

## 0.7.0 {#0-7-0}

### Breaking Changes

- CI 发布流程迁移至统一 `publish.py` 脚本，`release_ci.py` 仅保留构建职责，删除 `sync-releases.yaml` 和 `sync_cnb.py`
- 启用 `createUpdaterArtifacts`，构建产物新增 `.sig` 签名文件

### Added

- 新增应用自更新系统：
  - 集成 `tauri-plugin-updater` 和 `tauri-plugin-process`，支持检查、下载、安装、重启完整更新流程
  - 新增 `Updater.svelte` 组件，集成至 AppTitlebar，支持 idle/checking/available/downloading/downloaded/upToDate/error 七种状态
  - 更新弹窗展示当前版本与最新版本对比、更新日志（Markdown 渲染）、下载进度条，支持取消下载和失败重试
  - 生成 `latest-github.json` 和 `latest-cnb.json` 自动更新清单，随 GitHub Release 发布
  - 配置更新器签名密钥，构建时生成 `.sig` 签名文件用于校验
- 新增帮助文档锚点导航系统：
  - 新增 `helpAnnotations.ts` 注解预处理工具，支持 `@section` 和 `@link` 注解指令
  - 新增 `helpLinks.ts` 链接分类工具，识别外部链接、文档链接、同文档锚点
  - 集成至 MarkdownView 渲染管线，在 markdown-it core 阶段注入 `data-section`/`data-link` 属性
  - 支持文档内锚点平滑滚动定位，`$effect` 感知 pendingSection 避免与文档切换冲突
- 新增帮助文档前进/后退导航，标题栏集成前进/后退按钮，支持浏览历史栈，裁剪前进栈后追加
- 新增帮助文档：主窗口（`app-window-zh-CN.md`）、帮助窗口（`help-window-zh-CN.md`）、语音播报（`tts-zh-CN.md`）
- 新增帮助文档底部面包屑导航，替代原有版本信息展示
- 新增图标按钮颜色变体样式（`primary`/`info`/`success`/`warn`/`error`）
- 新增通用进度条组件样式 `progress.css`
- 新增 CNB 镜像同步：`sync-mirrors.yaml` 工作流将 GitHub 分支和 tag 同步至 CNB，`publish.py` 统一发布至 GitHub 和 CNB 双平台

### Changed

- 重构构建脚本：`update_version` 提取为独立模块，`builder` 移除版本同步职责，`targets` 模块重命名 `resolve_target`→`to_target` 并新增 `to_alise` 反向查询
- 重构标题栏为 `AppTitlebar` 和 `HelpTitlebar` 两个独立组件，移除 `label` 条件判断
- 更新器端点优先使用 CNB 镜像（`cnb.cool`），GitHub 作为备用
- 帮助文档导航结构优化，新增"界面操作"分组和语音播报节点
- 帮助文档搜索索引过滤 `@section`/`@link` 注解行，提升搜索准确性
- CI tauri-cli 移除缓存机制，改为始终从 GitHub Releases 下载

### Fixed

- 修复镜像同步工作流中 `git push <repo> <local>:<origin>` 参数顺序错误导致同步失败的问题

### Removed

- 移除 `sync-releases.yaml` 和 `sync_cnb.py`，发布逻辑由 `publish.py` 统一接管

---

## 0.6.0 {#0-6-0}

### Breaking Changes

- TTS 相关接口移除 `student_no` 参数，缓存键仅基于姓名生成，提高缓存命中率；`tts_cloud_model` 命令、`speak`/`speakNow` 方法、`TtsQueueItem` 类型签名全部简化

### Added

- 新增出勤状态点击快速切换，点名页和历史记录页的状态徽章支持点击循环切换下一个有效状态
- 新增标题栏窗口置顶按钮，点击切换 always-on top 状态，激活时背景高亮
- 新增帮助文档全文搜索功能：
  - HelpStore 构建纯文本索引，索引时剥离 Markdown 标记符号，保证搜索和关键词高亮不受格式干扰
  - 搜索弹层支持实时搜索、关键词主题色加粗高亮、结果片段截断展示
  - 键盘导航支持 ↑/↓ 移动选中、Enter 打开、Escape 关闭
- 新增帮助窗口标题栏搜索按钮，开关式交互控制弹层打开/关闭

### Changed

- TTS API Key 改为编译时通过 `env!` 宏嵌入，避免运行时环境变量缺失导致服务不可用
- 统一 TTS 命令导出命名为 `TtsCommand`（驼峰风格）
- 隐藏 app/help 窗口 decoration，避免默认标题栏先出现后消失的闪烁
- 升级前端依赖：Svelte 5.0→5.56、svelte-check 4.0→4.7、dompurify 3.4.13→3.4.14 等

### Fixed

- 修复帮助页面 `onMount` 异步返回 cleanup 导致的类型错误，回调改为同步返回清理函数

---

## 0.5.0 {#0-5-0}

### Breaking Changes

- 重构 TTS 服务架构，音频播放由后端迁移至前端控制，移除后端 `play` 函数和 `tts_play` 命令，移除 `rodio` 依赖
- TTS 后端 API 参数顺序调整为 `(student_no, name)`，`student_no` 改为必选，移除匿名缓存键支持
- 帮助窗口生命周期管理移交前端，移除 `windows_help_hide`/`close`/`destroy` 三个 Tauri 命令

### Added

- 新增 TTS 语音合成系统：
  - 新增 `TtsMode` 枚举（`Off`/`SystemNative`/`AICloud`等），支持本地浏览器语音、云端 AI 大模型、完全关闭三种模式
  - 新增 `TtsStore` 状态管理，实现播报队列的增删改查、模式切换及队列项状态追踪
  - 新增 `TtsScheduler` 队列调度器，驱动"加载→播放"流水线，支持暂停检测和打断
  - 新增 `TtsLoader` 异步资源加载器，根据模式分发加载逻辑，AI 模式通过后端 API 获取音频
  - 新增 `TtsPlayer` 播放控制器，支持 Web Speech API 和 HTMLAudioElement 双引擎，集成 AbortController 中断
  - 新增 `TtsController` 协调控制器，对外统一 speak/speakNow/pause/resume/cancel 接口
  - 新增基于 SHA256 哈希的 TTS 音频缓存机制，集成小米 Mimo TTS API，使用冰糖音色
  - 新增 `tts_cloud_model` 后端命令，合并音频生成与获取，一次调用返回 Base64 音频数据
  - 新增 `TTSMode`、`TtsPhase`、`TtsQueueItem` 类型定义，由 ts-rs 自动生成
- 新增 `TriSwitch` 三态开关组件，支持 -1/0/1 三种状态切换，带弹性动画和动态轨道背景色
- 新增 `TriSwitchState` 枚举及 `STATE_CONFIG` 配置，定义各状态的样式参数与标签映射
- 新增 `toTtsMode`/`toId` 工具函数，实现 TtsMode 枚举与数值 ID 互转
- 新增自定义标题栏组件 `Titlebar`：
  - 支持 Windows 11 贴靠布局（Snap Layout）悬停触发
  - 集成最小化、最大化/还原、关闭窗口控制按钮
  - 添加 GitHub 项目主页快捷按钮，通过 opener 插件打开外部链接
  - 使用 `data-tauri-decorum-tb` 和 `data-tauri-drag-region` 配合 decorum 插件实现拖拽
- 集成 `tauri-plugin-decorum`，启用 overlay titlebar 支持自定义标题栏
- 新增窗口管理权限：`core:window` 系列（关闭、居中、最小化、最大化、拖拽、切换最大化）、`decorum:allow-show-snap-overlay`
- 新增 `opener:allow-open-url` 权限至 app 窗口，支持通过系统浏览器打开外部链接
- 新增图片资源模块类型声明（`*.png`、`*.ico`）

### Changed

- 重构 TTS 服务为 `TtsController` + `WebViewTtsService` 两层架构，Controller 负责队列调度，WebViewService 简化为无状态播放器原语
- 重构 `TtsController` 为统一队列调度器，队列管理从 WebViewTtsService 迁移至 Controller
- 重构点名组件接入新版 TTS 调度架构，新增 TtsScheduler 生命周期管理
- 重构帮助窗口管理，移除 hide/close/destroy 控制权，集成 decorum 和 prevent 插件
- 重构主窗口初始化逻辑，移除 `init` 函数改为 `open` 懒加载创建，与帮助窗口保持一致
- 主窗口和帮助窗口均集成自定义标题栏，调整 Grid 布局行结构适配 titlebar 区域
- 帮助窗口标题栏显示"主界面"快捷按钮，支持快速返回主应用窗口
- 优化 CI Cargo 缓存策略，使用 `shared-key` 让不同架构共享 `~/.cargo/registry`
- 移除前端 `check` 命令中的 `svelte-kit sync`，简化执行流程
- 重命名 `navTree.ts` 为 `NavTreeUtils.ts`，`DataTimeUtils.ts` 为 `DateTimeUtils.ts`
- 规范化 `tsconfig.json` 路径别名配置，统一移除末尾多余逗号
- 应用名称从"自动点名应用"更新为"自动点名"

### Fixed

- 修复最小化窗口无法正常恢复显示的问题，在 `show()` 前调用 `unminimize()`
- 修复 TTS 播报时学生信息获取错误，改用 `student_no` 作为缓存键
- 修复语音关闭模式下仍向队列添加任务导致程序卡死的问题
- 修复 `$asserts` 资源目录别名拼写错误，更正为 `$assets`

### Removed

- 移除旧版 `TTSService` 单文件实现，改用 Store/Loader/Player/Scheduler/Controller 分层架构
- 移除后端 `tts_play` 命令，播放逻辑迁移至前端
- 移除 `rodio` 依赖，音频播放改由前端 HTMLAudioElement 处理

---

## 0.4.3 {#0-4-3}

### Added

- 集成 `tauri-plugin-prevent-default` 插件，禁用浏览器默认行为（右键菜单、F5/Ctrl+R 等快捷键），在窗口创建时通过手动注入模式注入脚本

### Changed

- 重命名 `git_commit_message.py` 为 `generate_commit_message.py`

### Fixed

- 修复帮助文档链接 ID 提取逻辑，正确匹配特殊文档（README、CHANGELOG、RELEASE_NOTES、LICENSE）及普通文档的多种路径格式
- 修复帮助文档链接中 `string | number` 联合类型无法赋值给 `string` 类型的 TypeScript 类型错误

---

## 0.4.2 {#0-4-2}

### Changed

- 重命名 `default.json` 为 `app.json`
- 重构 help 窗口权限配置，新增 `help.json` 能力文件，与 `app.json` 解耦，help 窗口仅授予 `opener:allow-open-url` 权限并限定白名单，app 窗口仍保留 `dialog:default` 权限

### Fixed

- 修复 `app.json` 能力文件中窗口名称未从 `main` 改为 `app` 导致文件对话框权限不足的问题
- 修复批量选择学生时弹窗缺少"修改学生"标题的问题
- 修复 `studentStore.get()` 中 BigInt 类型的 ID 为 0 时被三元表达式误判为假值导致无法编辑学生的问题
- 优化点名次数输入体验：将输入框改为 `text` 类型并添加 `inputmode="none"` 防止触摸屏弹出软键盘，新增左右加减按钮方便调节次数
- 修复 `label` 内嵌多个交互元素导致的点击事件错乱和键盘聚焦异常问题，将 `label` 替换为 `div`
- 修复 `open-props/style` 模块缺少 TypeScript 类型声明导致 Svelte 导入报错的问题
- 修复 `metaData.nodes` 类型不匹配 `TreeNode` 的问题，添加类型断言确保节点 id 与键名一致

### Removed

- 移除 `global.css`，涉及的样式改为使用 `tokens.css`

---

## 0.4.1 {#0-4-1}

### Fixed

- 修复 CI 构建时 tauri-cli 预编译包解压至项目根目录导致覆盖仓库 `README.md` 的问题
- 将 tauri-cli 解压目标从项目根目录改为 `resources/tauri/`，同步更新 `actions/cache` 路径及 `tauri_cli.py` 候选路径

---

## 0.4.0 {#0-4-0}

### Breaking Changes

- 重构目录结构，新增 `root_dir` 区分应用根目录与数据目录，`base_dir` 重命名为 `user_data_dir`
- 重命名 `webview_dir` 为 `webview2_dir`，统一命名规范
- 配置常量生成改由 Python 脚本 `generate_config_constants.py` 驱动，`build.rs` 不再内联解析逻辑

### Added

- 新增 Windows ARM64 (aarch64-pc-windows-msvc) 架构的 CI 构建与发布支持
- 新增 Python 构建脚本工具链（`scripts/common/`），包含版本号处理 `version.py`、Git 操作 `git.py`、tauri-cli 查找 `tauri_cli.py`、打包 `packager.py`、构建 `builder.py`、目标解析 `targets.py`、日志 `logger.py` 模块
- 新增本地构建发布脚本 `release_local.py`，支持指定版本号和多架构（x64/arm64/all）构建
- 新增 CI 发布脚本 `release_ci.py`，将 GitHub Actions Release workflow 中的构建与发布逻辑迁移至 Python，build 与 publish 职责分离
- 新增配置常量自动生成脚本 `generate_config_constants.py`，从 `resources/develop/config-keys` 生成 Rust 和 TypeScript 常量
- 新增帮助窗口系统：
  - 新增 `app_window.rs` 和 `help_window.rs` 窗口管理模块
  - 新增 `cmd/windows.rs` 和 `cmd/help.rs`，暴露窗口管理与文档加载 Tauri 命令
  - 新增 `help.html` 入口页面及 `Help.svelte` 组件
  - 新增 `MarkdownView.svelte` 通用 Markdown 渲染组件，集成 markdown-it、highlight.js、DOMPurify
  - 新增 `NavTree.svelte` 通用树形导航组件，支持递归展开、外部跳转自动折叠
  - 新增 `helpStore` 状态管理，基于 Svelte 5 `$state` 实现文档内容加载与缓存
  - 新增 `buildNavTree` 工具函数，从 meta.json 构建有序导航树
  - 新增 `resources/help/meta.json` 导航配置，覆盖应用全部功能模块
- 新增帮助文档体系（`resources/help/docs/zh-CN/`），包含概览、快速开始、单次点名、自动结束点名、手动暂停点名、添加学生、批量导入、编辑学生、删除学生、导出学生、编辑记录、导出记录共 12 篇中文帮助文档
- 新增帮助窗口底部信息栏，展示应用版本、分支、提交哈希、构建时间
- 新增 `TreeNode`、`NavItem` 类型定义
- 新增 `WindowsCommand`、`HelpCommand` 前端命令调用模块
- 新增 `AppInfo` 懒加载单例（`LazyLock`），`app_info()` 返回 `&'static AppInfo`
- 新增 `root_dir()` 公共函数及 Tauri 命令
- 新增版本校验 job，CI 发布时阻止 alpha/beta 版本发布（仅允许 rc 及以上）
- 新增草稿 Release 支持，便于正式发布前验证构建产物

### Changed

- 重构 Release workflow，将构建和发布拆分为独立 job，支持多架构并行构建与统一发布
- 引入 uv 管理 Python 环境，替代系统 Python
- 重构版本预发布等级评估机制，`version.validate` 的 `strict` 参数改为 `min_level`
- 重构 `update_version.py`，复用 `common.version` 模块校验版本号
- 重命名 `config-keys` 为 `config.key`，`config.rs` 为 `app_config_keys.rs`，`config.ts` 为 `AppConfigKeys.ts`
- 重构 `AppInfo` 从 `entity` 模块移至 `config` 模块，改为 `LazyLock` 懒加载单例
- 重构 `build.rs`，移除内联配置解析逻辑，改为调用 `generate_config_constants.py`
- 重构应用入口：`index.html` 重命名为 `app.html`，`main.ts` 重命名为 `app.ts`，`app.d.ts` 重命名为 `types.d.ts`，`main_window.rs` 重命名为 `app_window.rs`
- 重构文档加载路径统一使用 `root_dir()`
- 优化帮助文档 Markdown 渲染效果：支持文档内链接跳转、外部链接通过系统浏览器打开、长代码块自动换行
- 优化 NavTree 导航树样式：箭头图标缩小、第一层级文字加粗、激活态改为透明背景加粗
- 优化构建脚本：构建前自动同步版本号并校验工作区干净状态、构建后还原版本文件
- 优化 `git.are_clean` 函数返回类型，新增 git status 原始输出

### Fixed

- 修复版本号占位符不一致问题，统一使用 `0.1.0-dev`
- 修复 CI workflow 中 `INPUT_VERSION` 环境变量传递缺失、语法错误（等号改冒号）、拼写错误（INOUT → INPUT）
- 修复 CI Python IO 流编码问题，设置默认 UTF-8 编码
- 修复 arm64 构建缺少 msvc-dev-cmd 环境配置的问题
- 修复 `help_load_readme` 中 README 内 en-US 跳转链接导致渲染错误的问题
- 修复帮助文档文件名格式：下划线改为连字符（`_zh-CN` → `-zh-CN`）
- 修复 `helpStore` 中 `SPECIAL_LOADERS` 键名与 meta.json 节点 ID 不匹配的问题
- 修复 MarkdownView 特殊文档链接匹配规则过于严格的问题，支持任意路径引用
- 修复 `AppInfo` 引用无法直接解引用的问题
- 修复生成的配置常量文件名错误的问题

### Removed

- 移除旧版构建脚本 `release.py`
- 移除 `build.rs` 中内联的配置解析逻辑

---

## 0.3.0 {#0-3-0}

### Breaking Changes

- 迁移出勤状态从硬编码常量至数据库存储，`AttendanceStatusBadge` 组件 `code` 属性重命名为 `id`，前端调用需同步更新
- 移除 `constants/AttendanceStatus.ts`，改由 `types/AttendanceStatus.ts` 导出
- 扩展 `Result` 枚举：新增 `Info`，重命名 `Warn` 为 `Warning`，影响消息处理逻辑

### Added

- 新增表格排序功能，学生管理、点名、历史记录三个页面均支持单击表头排序
- 新增 `ArrowsDownUpIcon` 图标标识可排序列
- 新增点名后表格自动滚动到底部功能
- 新增"允许重复点名"开关，关闭后全部点完时自动清空列表
- 新增三步导入向导组件：选择文件 → 配置列映射 → 导入与冲突处理
- 新增 `AttendanceStatusDefinition` 数据库表及历史数据迁移
- 新增出勤状态实体类、Repository、Service、Command 全套后端实现
- 新增三个前端出勤状态接口：创建、更新、获取全部
- 新增 `AttendanceStatusStore.svelte.ts` 全局状态管理
- 新增 `Switch` 通用开关组件
- 新增 `card-group` 类支持横向分散排列
- 新增 `budge-button` 类替代 `budge` 类包裹按钮
- 新增版本号统一同步脚本 `sync-version.py`

### Changed

- 重构 `EditRecord` 组件使用 store 获取状态列表
- 重构出勤状态相关组件统一使用 store 获取数据
- 重构历史记录页面过滤逻辑
- 重构点名页面数组操作，由 `filter` 改为 `[...records]` 避免修改原数组
- 重构点名页面默认排序实现，不再通过 `reverse` 翻转
- 重构导入组件布局：外部遮罩不可点击、移除关闭按钮、调整标题样式
- 提取排序 key 为共享常量
- 提取 `switch` 样式到共享 CSS 文件
- 改为仅按点名时间排序时显示分组色块
- 改为从 `VERSION` 环境变量读取版本号，缺省使用 `CARGO_PKG_VERSION`
- 新增应用信息实体类 `version` 字段，初始化时自动从环境变量获取
- 添加 ESLint 及 Svelte 相关开发依赖，初始化 ESLint 配置

### Fixed

- 修复 CI 分支名显示为 "HEAD" 及提交数为 1 的问题
- 修复表头文字可被选中的问题
- 修复点名器在动态学生列表下获取空 ID 导致后端 panic 的问题
- 修复 `EditRecord` 未选择更新项时"确定"按钮仍启用的问题
- 修复点到学生状态显示为"缺勤"的问题（状态值统一 +1）
- 修复非时间排序时仍然自动滚动到底部的问题
- 修复 `type` 类型的异常导入
- 修复应用信息 `commit_time` 与 `build_time` 分隔符

### Removed

- 移除旧版导入组件，统一使用新导入向导入口

---

## 0.3.0-rc.2 {#0-3-0-rc2}

### Added

- 新增版本号统一同步脚本 `sync-version.py`，支持一键同步 `pyproject.toml`、`tauri.conf.json5`、`Cargo.toml`、`package.json` 中的版本号，自动校验语义化版本格式并执行 `uv lock` 同步锁文件

### Changed

- 改为从 `VERSION` 环境变量读取版本号，缺省使用 `CARGO_PKG_VERSION`，并自动去除 `v`/`V` 前缀
- 调整 `BUILD_TIME` 格式化方式，去除时区括号部分
- 页脚版本号改用动态获取的 `APP_INFO.version`，替代硬编码值
- `commit_time` 与 `build_time` 分隔符统一改为 `#`
- 新增应用信息实体类 `version` 字段，初始化时自动从环境变量获取
- 添加 ESLint 及 Svelte 相关开发依赖，初始化 ESLint 配置文件 `eslint.config.js`
- 将 `@eslint/js` 从 `dependencies` 移至 `devDependencies`

### Fixed

- 修复 CI 构建时获取不到版本号的问题，确保 `VERSION` 环境变量正确传递

### Removed

- 移除旧版导入组件，统一使用新导入向导入口

---

## 0.3.0-rc.1 {#0-3-0-rc1}

### Breaking Changes

- 迁移出勤状态从硬编码常量至数据库存储，`AttendanceStatusBadge` 组件 `code` 属性重命名为 `id`，前端调用需同步更新
- 移除 `constants/AttendanceStatus.ts`，改由 `types/AttendanceStatus.ts` 导出
- 扩展 `Result` 枚举：新增 `Info`，重命名 `Warn` 为 `Warning`，影响消息处理逻辑

### Added

- 新增表格排序功能，学生管理、点名、历史记录三个页面均支持单击表头排序，支持中文拼音排序，排序方向通过图标指示
- 新增 `ArrowsDownUpIcon` 图标标识可排序列
- 新增点名后表格自动滚动到底部功能
- 新增"允许重复点名"开关，关闭后全部点完时自动清空列表
- 新增三步导入向导组件：选择文件 → 配置列映射 → 导入与冲突处理
- 新增 `AttendanceStatusDefinition` 数据库表及历史数据迁移
- 新增出勤状态实体类、Repository、Service、Command 全套后端实现
- 新增三个前端出勤状态接口：创建、更新、获取全部
- 新增 `AttendanceStatusStore.svelte.ts` 全局状态管理
- 新增 `Switch` 通用开关组件
- 新增 `card-group` 类支持横向分散排列
- 新增 `budge-button` 类替代 `budge` 类包裹按钮
- 仅按点名时间排序时显示分组色块，切换其他排序键时自动隐藏

### Changed

- 重构 `EditRecord` 组件使用 store 获取状态列表，过滤 id=0 的缺省状态
- 重构出勤状态相关组件统一使用 store 获取数据
- 重构历史记录页面过滤逻辑
- 重构点名页面数组操作，由 `filter` 改为 `[...records]` 避免修改原数组
- 重构点名页面默认排序实现，不再通过 `reverse` 翻转
- 重构导入组件布局：外部遮罩不可点击、移除关闭按钮、调整标题样式
- 提取排序 key 为共享常量
- 提取 `switch` 样式到共享 CSS 文件

### Fixed

- 修复 CI 分支名显示为 "HEAD" 及提交数为 1 的问题
- 修复表头文字可被选中的问题
- 修复点名器在动态学生列表下获取空 ID 导致后端 panic 的问题
- 修复 `EditRecord` 未选择更新项时"确定"按钮仍启用的问题
- 修复点到学生状态显示为"缺勤"的问题（状态值统一 + 1）
- 修复非时间排序时仍然自动滚动到底部的问题
- 修复 `type` 类型的异常导入

---

## 0.2.0 {#0-2-0}

### Added

- 新增 `clickOutside` 动作，支持点击弹窗外部关闭，可配置排除元素
- 新增 `updatePosition` 通用定位函数，支持视口边界检测与自适应
- 新增 `Result` 枚举类型（Doing/Success/Warn/Error/None）
- 新增导出文件名自动添加时间戳避免覆盖
- 新增导出状态反馈（进行中/成功/失败）
- 新增记录导出全部、筛选后、选中三种模式，集成 Tauri 文件保存对话框
- 新增应用启动窗口自动居中
- 新增 `text.css` 文本样式组件，支持标题/副标题/内容及状态颜色变体
- 新增 `card.css` 卡片组件样式及背景色变量 `--color-card`

### Changed

- 重命名 `dialog.css` 为 `popup.css`，调整间距与最小宽度
- 迁移边框颜色变量层级（`--gray-3` → `--gray-10` 映射调整）
- 更新表单元素样式：复选框/单选框主色调、输入框大圆角、焦点高亮、禁用状态光标
- 添加按钮、输入框占位符、工具栏等 `user-select: none` 防止误选
- 为 `AttendanceStatusBadge` 组件新增 `selected` 属性
- 重构点名页面工具栏结构，统一按钮样式类
- 统一使用 `anyhow` 处理错误上下文
- 替换后端 `println!` 为 `info!`/`debug!` 宏
- 移除后端不必要的返回值处理（`student_batch_delete`、`student_export`）
- 移除前端多处调试日志及冗余点击事件

### Fixed

- 修复点名结果展示区域第一次点名时不滚动的问题
- 修复记录历史页面刷新按钮因 `this` 上下文丢失导致无法访问私有字段的问题
- 修复导出文件时 Windows 系统下确认覆盖已有文件失败的问题
- 修复图标按钮禁用状态下仍显示激活背景色的问题
- 修复后端服务层考勤状态码映射错误

---

## 0.1.0 {#0-1-0}

基于 0.1.0-rc.1 的首个正式发布版本，包含全部新增功能、改进和修复。以下为 rc.1 之后的增量变更。

### Added

- 新增完整 CSS 变量设计系统，涵盖颜色、间距、字体、圆角、阴影、过渡等设计令牌
- 新增布局组件：侧边栏、导航栏、工具栏、页脚、标题栏
- 新增表单组件：输入框、选择器、文本域及全局重置样式
- 新增表格组件，支持固定表头、行悬停、自定义滚动条
- 新增反馈组件：弹窗（`Dialog`/`Popup`）、覆盖层（`Overlay`）、状态徽章（`Badge`）
- 新增按钮体系：图标按钮、文字按钮、按钮组，支持 yes/warn/error 类型
- 新增搜索组件，支持焦点状态交互
- 新增点名引擎，动画间隔 120ms，持续时间 720ms，结果展示 1200ms
- 新增构建时自动注入 Git 分支、提交次数、提交哈希、构建时间到前端
- 新增变更日志生成脚本，自动输出 Markdown 格式提交记录

### Changed

- 统一 CSS 类名命名规范，提升语义化
- 切换默认中文字体为 "Microsoft Yahei"
- 调整表格结果面板高度比例为 20%
- 调整按钮组布局从 `inline-flex` 改为 `flex`，支持右对齐
- 调整图标按钮使用 `aspect-ratio: 1` 保持正方形比例
- 移除全局样式中的冗余代码，将样式拆分为独立模块文件
- 移除内联样式，统一使用 CSS 类
- 移除废弃的 overlay、dialog、field 相关样式规则
- 重构模块导入顺序，按字母排列提升可读性

### Fixed

- 修复点名页面无记录时布局跳动问题
- 修复学生编辑功能中更新数据不一致的问题（使用数据库返回的最新数据）
- 修复历史记录页面搜索图标大小与其他页面不一致的问题
- 修复禁用状态颜色变量拼写错误（`diasbled` → `disabled`）
- 修复导入学生组件中 ImportCommand 路径错误
- 修复应用信息命令中调试宏调用错误

---

## 0.1.0-rc.1 {#0-1-0-rc1}

首个候选发布版本。所有变更已并入 [0.1.0](#010)，以下为架构与核心实现概要。

### Added

- 新增点名状态机（空闲 → 动画 → 选人 → 展示），支持单次与连续点名模式
- 新增学生 CRUD 操作，支持软删除、恢复、按学号/姓名搜索、批量删除/恢复
- 新增考勤记录批量编辑，支持修改考勤状态（缺勤/出勤/迟到/早退/请假）和备注
- 新增 Excel 导入功能，支持列映射配置、表头行数设置、重复数据冲突检测（覆盖/跳过/保留）
- 新增 Excel 导出功能，支持全部或选中学生导出
- 新增路径管理模块，支持安装模式与便携模式（通过 `portable.mode` 文件检测），自动适配数据/配置/缓存/日志目录
- 新增 SQLite 数据库初始化及版本化迁移机制，迁移文件自动校验哈希
- 新增 Svelte 5 前端框架及 TypeScript 支持，侧边栏导航三页面架构
- 新增统一弹窗管理系统及 Phosphor 图标库、Open Props 设计令牌
- 新增 Rust 后端分层架构（cmd/service/repo）
- 新增前端路径别名（`$components`、`$stores`、`$utils` 等）
- 新增跨平台开发启动脚本（Windows、macOS/Linux）
- 新增单元实例运行检测

### Changed

- 统一使用 `anyhow` 处理错误上下文
- 实现数据库连接池懒加载单例，支持开发/生产环境独立数据库文件
- 实现日志系统控制台、文件双输出
- 重构前端状态管理为 Store 类（`StudentStore`、`RecordStore`）
- 封装命令调用层（`StudentCommand`、`RecordCommand`、`ImportCommand`、`RollcallCommand`）
- 统一组件样式至 CSS 变量驱动的设计系统，移除硬编码
- 合并冗余批量更新接口（状态+备注合并为单一批量更新）
- 优化事务处理确保数据一致性
- 增强用户界面错误提示信息

### Fixed

- 修复学生更新时学号冲突检测逻辑，允许更新自身学号
- 修复记录创建后 ID 获取失败的问题
- 修正学生批量删除和恢复 SQL 条件中的字段名错误（`ids` → `id`）
- 修复事务提交后继续查询导致的错误（调整事务内操作顺序）
- 修复 Windows 平台便携模式和安装模式下资源路径计算异常
- 修复前端学生编辑组件中多选状态下的空值处理及数据绑定问题
- 修复导入组件中 `Map` 类型操作错误（使用 `get/set/delete` 替代索引访问）
- 修复历史记录页面自动重复加载数据的问题
- 修复学生创建对话框遮罩点击意外关闭的问题
- 修复开发环境下 JSON 日志配置导致的构建失败
