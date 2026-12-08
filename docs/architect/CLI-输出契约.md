# CLI 输出契约与参数解析

> 状态：**已落码**（2026-12-02 结构性重写，分支 `temp`；上一版 2026-10-27 `feat/cli-contract`）。
> 关联：`backend/src/cli.rs`、`backend/src/cli/args.rs`、`backend/src/cli/doctor.rs`、
> `backend/src/startup.rs`、`backend/src/lib.rs`、`backend/src/main.rs`

---

## 1. 结论先说

1. **解析的产物是一个 `Invocation`，不是一个布尔值**。上一版 `parse` 返回 `Option<Invocation>`，
   只能回答「是不是命令」；图形界面那一支拿不到任何东西，于是「更新后带参数重启」「启动参数控制行为」
   都无处安放。现在 `Invocation` 有两个互斥分支：`Command { command, format }` 与 `Gui(Launch)`。
2. **命令表只有一份**。`SPECS` 同时供标志识别、`--help` 渲染与错误信息取规范写法。
   上一版这三处各写一遍，加一条命令要改三处。
3. **一条命令一个职责**。`--build-info` 只讲版本域、`--app-paths` 只讲路径域、`--doctor` 只讲判定域。
   上一版 `--doctor` 是「前两条命令的 rows 拼起来 + 自检」，26 行输出里 19 行是逐字复制；现在 13 行，
   多出来的信息全是新的（WebView2 运行时版本、日志新鲜度、磁盘余量）。
4. **退出码只有三档**：`0` 全部成功，`1` 运行失败或自检存在失败项，`2` 用法错误。
   `--doctor` 出现 `[FAIL]` 必须退 1，否则它进不了任何脚本与工单流程。
5. **`--` 之后一律是继承参数**。更新重启时安装器把原命令行转发回来，新版本不认识也必须忽略。
6. **`--mode` 已退役**：它输出的值与 `--app-paths` 的 `form` 行完全相同，而这个名字要留给未来的
   启动选项（`--mode portable` 之类）。脚本改用 `rollcaller --app-paths --json` 取 `.form`。

---

## 2. 为什么 `parse` 必须一次解完

### 2.1 上一版的形状

```
main() → cli::handle_cli_args() → exit        —— 返回 ()，命令行到此为止
       → console::attach()
       → run()                                —— 没有入参
```

`handle_cli_args()` 在「不是命令」时静默返回，传不回任何东西；`run()` 也没有接收位。所以哪怕只是
想加一个 `--route=...`，都要同时改 `args`、`cli`、`main`、`lib` 四处签名。

### 2.2 现在的形状

```
main() → lib::start()
           ├─ cli::parse_or_exit() → Launch（没有 CLI 意图时才有返回值）
           │    └─ 命中命令：attach(Mandatory) → 打印 → exit(0/1/2)
           ├─ console::attach(OptIn)
           └─ run(launch)
```

`Launch` 是启动选项唯一的通路：

```rust
pub struct Launch {
    pub inherited: Vec<OsString>,   // `--` 之后的参数
}
```

今天的字段只有一个，但**位置**是确定的：`cli` 产出、`lib::start` 传递、`bootstrap` 消费（启动时把非空的
继承参数记一行日志）。将来的路由、窗口、更新来源都加在这里，不需要再动 `main`。

### 2.3 顺带解决的问题

- `std::env::args()` 遇到非 UTF-8 参数会 **panic**。更新重启转发回来的是任意字节，所以 `parse` 收
  `OsString`，非 UTF-8 项按位置参数忽略（用户手敲不出这种参数）。
- `main.rs` 从 7 行降到 3 行，`cli` / `console` 从 `pub mod` 收回私有——它们之前的 `pub` 不是 API 意图，
  只是 `main` 与 `lib` 是两个 crate 不得已。

---

## 3. 输出契约

| 维度       | 约定                                                                                     |
|:-----------|:-----------------------------------------------------------------------------------------|
| stdout     | **只放数据**（人类视图或 JSON），绝不放日志                                              |
| stderr     | **只放诊断**：用法错误、运行失败                                                         |
| 单值命令   | `-v` 输出裸值，便于 `V=$(rollcaller -v)`                                                  |
| 多字段命令 | 对齐的 `key: value`；键名与 `--json` 的键一致（人类视图允许是子集，不允许造键）            |
| JSON       | 恰好一个对象；`--build-info` / `--app-paths` 直接复用 Rust 类型的 `Serialize`，形状与 IPC 同构 |
| 时间       | 人类视图与 JSON 同为规范 ISO 8601 串（UTC、恒三位小数、`Z` 后缀）                          |
| 退出码     | `0` 全部成功，`1` 运行失败或自检存在失败项，`2` 用法错误                                |

CLI 模式下**没有日志，而且结构上不可能有**：`parse_or_exit` 在 `tauri::async_runtime::block_on` 之前
就 `exit`，而 `logger::init()` 在 `bootstrap::init()` 里。唯一的纪律是**不要让 CLI 命令调 `bootstrap::*`**。
`app_info()` / `app_paths()` 都是纯 `LazyLock`（读文件 / 算路径），不碰日志、不碰数据库。

### 3.1 样例（dev 构建实测）

```
$ rollcaller --build-info
version     : 0.1.0-dev
commit      : develop@9891ef6f62-2546
commit_time : 2026-12-01T14:52:54.000Z
build_time  : 2026-12-01T14:58:36.961Z
target      : x86_64-pc-windows-msvc
mode        : dev
```

```
$ rollcaller --doctor
rollcaller 0.1.0-dev

form       : Develop
target     : x86_64-pc-windows-msvc
exe        : D:\Rust\rollcaller\backend\target\x86_64-pc-windows-msvc\debug\rollcaller.exe
commit     : develop@9891ef6f62-2546
build_time : 2026-12-01T14:58:36.961Z
root       : D:\Rust\rollcaller

自检：通过 5 项，警告 0 项，失败 0 项
  [ OK ] data_dir_writable  D:\Rust\rollcaller\data\data（可写）
  [ OK ] logs_dir           D:\Rust\rollcaller\data\logs\f（可写；4 个文件，共 42.3 KiB；最新一条 11 小时前）
  [ OK ] database_file      D:\Rust\rollcaller\data\data\tttold.db（大小 7.4 MiB）
  [ OK ] webview2_runtime   158.0.4370.45
  [ OK ] disk_free          数据目录所在卷剩余 77.1 GiB

目录清单见 `rollcaller --app-paths`，构建细节见 `rollcaller --build-info`。
```

---

## 4. 人类视图与 JSON 的关系

**JSON 是唯一权威**，人类视图是它的**子集投影**：可以少字段、可以改顺序、可以合成一行，但**不能出现
JSON 里没有的键**。

上一版用「人类视图的键集 == JSON 的键集」的全等断言来防漂移，代价是必须把 `os`、`arch`、`commit_hash`、
`abbreviated_hash` 全部展示出来——其中 `os`+`arch` 已被 `target` 覆盖，`abbreviated_hash` 是 `commit_hash`
的前缀。信息量没增加，行数翻倍。

现在的规则：

| 命令 | 省略的键 | 合成的键 | 理由 |
|:---|:---|:---|:---|
| `--build-info` | `os`、`arch`、`commit_hash`、`abbreviated_hash` | `commit`（`ref@短hash（次数）`）、`mode`（`dev`/`prod`） | 一个事实只说一遍；`mode` 来自 `cfg!(mode = "prod")`（build.rs 由 `PROFILE` 推导），**不进 `AppInfo`**，否则 ts-rs 生成物与前端要同批改 |
| `--app-paths` | 无 | 无 | `form` 与八个目录都是独立事实 |

对应两条测试：`human_view_is_a_subset_of_json`（`--app-paths` 仍要求键集完全相等，`--build-info` 允许
声明的派生键）、`help_lists_every_command`（帮助必须列出每条命令，且环境变量名取自常量）。

> 想按 key 取 JSON 的字段顺序不要指望 `serde_json`：默认 `Map` 是 BTreeMap，序列化后按字母序。
> 打开 `preserve_order` 会改变全仓 JSON 形状（含 IPC），代价远大于收益。

---

## 5. `--doctor`：三态、退出码与检查项

### 5.1 三态

| 级别 | 含义 | 影响退出码 |
|:---|:---|:---|
| `Ok` | 正常 | 否 |
| `Warn` | 正常但值得知道（首次启动前目录还没建、日志为空、磁盘偏紧） | 否 |
| `Fail` | 会导致应用不可用（不可写、缺 WebView2 运行时、磁盘快满） | 是 |

上一版只有 `bool`，于是**全新机器上两项报红**：`database_file` 不存在（那是首次启动前的正常态）、
`webview2_dir` 不存在（`ensure_directories` 每次启动才创建）。健康机器的报告一片红，等于没有报告。

### 5.2 检查项

| 名称 | 判定 |
|:---|:---|
| `data_dir_writable` | 目录存在且探针可写；不存在 → `Warn` |
| `logs_dir` | 可写性之外报「文件数 / 总量 / 最新一条多久前」，日志停在几天前是最强的排障线索 |
| `database_file` | 存在报大小；不存在 → `Warn`（首次启动时创建） |
| `webview2_runtime` | 读注册表 `pv`（HKLM `WOW6432Node` → HKCU 兜底），缺失 → `Fail` |
| `disk_free` | 数据目录所在卷剩余：`< 128 MiB` → `Fail`，`< 1 GiB` → `Warn` |

`webview2_runtime` 是上一版最实质的漏洞：它查的 `AppPaths::webview_dir` 是**应用自己的 WebView2 用户
数据目录**（`cache\webview2`，每次启动必建），不是机器上的运行时。真正白屏的机器上它会报 `[ OK ]`。

**只读**：探针写完立刻删，不创建目录、不连数据库、不初始化日志。目录不存在时 `free_bytes` 退到最近的
已存在祖先——卷是同一个。

### 5.3 `--json`

```json
{ "ok": true, "app": { … }, "exe": "…", "paths": { … },
  "checks": [ { "name": "disk_free", "level": "ok", "detail": "…" } ] }
```

`ok` 是总体结论（没有任何 `Fail`），消费方不需要自己遍历 `checks`。上一版没有这个字段。

---

## 6. `--` 与更新重启

### 6.1 故障模型

`nsis.rs::compose_nsis_args` 会把**当前进程的全部 argv** 经 `/ARGS` 转发给重启后的新版本。假设：

1. v1.1 支持 `--route=#/app/student`，用户带着它启动图形界面；
2. v1.2 把参数改名为 `--open`；
3. 用户在 v1.1 里点更新 → 安装器重启 → 新进程拿到 `--route=...`。

没有 `--` 时，第 3 步命中「未知 `-` 参数 → 退 2」，**更新完应用起不来**。这正是「位置参数必须忽略」当初要防的事故，只是从位置参数换成了 flag。

反过来也成立：**`--` 只能发给认得 `--` 的版本**。载荷未必比运行版本新，所以「没有参数可继承」时不下发 `/ARGS`——见 §6.2 第一条。

### 6.2 规则

```
/P /UPDATE /R /ARGS -- <逐项转义的原启动参数>
```

- **没有启动参数要继承时，不下发 `/ARGS`**（命令行只到 `/P /UPDATE /R`）。裸 `--` 不仅本就没有意义，
  且会让无法识别 `--` 的版本在参数解析阶段返回 2；
- 有参数可继承时，`/ARGS` 后固定插 `--`（`compose_nsis_args` 里一行）；
- 新进程见到 `--` 后，把剩余参数全部收进 `Launch.inherited`：**能用就用，不认识就忽略，绝不退 2**；
- 用户手敲的未知 `-*` 仍然退 2——第一次启动就会知道拼错了，不会等到更新后才发现。

严格性只保留给「用户亲自敲的那一段」，继承段宽松。这条边界是可测试的：
`double_dash_switches_to_passthrough` 与 `inherited_args_never_trigger_commands`。

### 6.3 顺带修掉的语义

带 `--doctor` 之类命令启动的进程本来就不可能存活到点更新（打印完就退出），但**未来的启动选项**会随
进程存活。`--` 让「继承的 `-v`」永远不会变成「打印版本号然后退出」。

---

## 7. 还没接上的两处

1. **单实例**：`lib.rs` 的 `single_instance::init(|_app, _args, _cmd| {})` 把第二次启动的参数全丢了。
   将来「再启动一次带参数，让已运行实例跳到某个页面」要在这里把 `_args` 解析成 `Launch` 并投进
   `NavState`（`state/nav.rs`），复用窗口已注册的 `nav_take_pending` 通道。
2. **`--config` / `--db-info` / `--check-update`** 仍不做。`--db-info` 的价值最高（打包后第二大类故障是
   数据库/迁移），但它需要「只读开库 + schema 版本 + 迁移列表」的独立设计，不能顺手塞进 `--doctor`。

---

## 8. 不要做

1. **不引 clap**。需要的是「一个结构体 + 一张表」（`SPECS` 约 40 行），不是命令树框架；`--json` 这种
   「全局修饰符 + 一次只跑一条命令」的形态在 clap 里反而要额外拆。等真需要 `--flag=value`、`-abc`
   组合、shell 补全时再引，`Invocation` 可以原样留着。
2. **不要给 `AppInfo` 加展示字段**（如 `mode`）。它是 IPC 类型，动一下 ts-rs 生成物与前端要同批改。
3. **不要对位置参数报错**。NSIS 会转发原启动参数。
4. **不要让 `--doctor` 复制 `--app-paths` 的清单**。要看完整路径就再跑一条命令。
5. **不要给 `--doctor` 加 `--fix`**。修目录、装运行时不属于 CLI 的职责，且这类动作在只读诊断里最容易
   把现场破坏掉。
6. **不要把帮助文本塞进 stderr**（`-h` 是正常输出，退出码 0），也不要给 `-h` 加 `--json`。

---

## 9. 本次变更清单（相对 2026-10-27 版）

| 变更 | 影响 |
|:---|:---|
| `parse` 返回 `Invocation`，新增 `Launch` | 内部 API；外部命令行行为只有 `--` 一条新增 |
| `--mode` 退役 | **破坏性**：`rollcaller --mode` 现在退 2 |
| `--build-info` 10 行 → 6 行 | **破坏性**：脚本若按行号/字段名取 `os`/`arch`/`commit_hash` 需改用 `--json` |
| `key : value` → `key: value` | 冒号前不再有一个空格 |
| `--doctor` 报告化，`checks[].ok` → `checks[].level` | **破坏性**：JSON 消费方需改字段名 |
| `--doctor` 自检失败退 1 | 新行为 |
| `--app-paths` 的 `webview_dir` 修正分隔符（`cache/webview2` → `cache\webview2`） | 同一目录，只是字符串不再混用斜杠 |
| `--app-paths` 的 `mode` 行改名为 `form` | **破坏性**：取 `.mode` 的脚本改取 `.form`；`mode` 一词此后只指构建态（`dev`/`prod`） |
| `--doctor` 头部由单行点分隔改为逐行字段，自检与退出码文案重写 | 人类视图；`--json` 形状不变 |
