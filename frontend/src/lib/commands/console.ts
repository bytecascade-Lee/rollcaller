/**
 * 控制台桥：把前端 `console.*` 转发到后端日志
 */
import {invoke} from "@tauri-apps/api/core";

/** 单条日志的字符上限 */
const MAX_LENGTH = 2000;

/** 已安装标记 */
let installed = false;

/** 从 `new Error().stack` 里取第一条业务帧，返回 `src/...:行` */
function parseSource(stack: string | undefined): string | undefined {
  if (!stack) {
    return undefined;
  }
  // 首行是 `Error` 标题，其后第 1 帧是包装函数自己，从第 2 帧开始找
  for (const line of stack.split("\n").slice(2)) {
    const hit = /\(?([^()\s]+):(\d+):(\d+)\)?\s*$/.exec(line.trim());
    // 跳过桥自身的帧
    if (hit && !hit[1].endsWith("/commands/console.ts")) {
      return `${normalize(hit[1])}:${hit[2]}`;
    }
  }
  return undefined;
}

/** 去掉 Vite / WebView 的 origin 与查询串，只留应用内路径 */
function normalize(frame: string): string {
  try {
    return new URL(frame).pathname.replace(/^\/+/, "");
  } catch {
    return frame;
  }
}

/** 参数展开成一行，与 console 一样用空格分隔 */
function describe(args: unknown[]): string {
  const text = args.map(describeValue).join(" ");
  return text.length > MAX_LENGTH ? `${text.slice(0, MAX_LENGTH)}…` : text;
}

function describeValue(value: unknown): string {
  if (typeof value === "string") {
    return value;
  }
  if (value instanceof Error) {
    return `${value.name}: ${value.message}`;
  }
  if (typeof value === "object" && value !== null) {
    return stringify(value);
  }
  return String(value);
}

/** 对象转 JSON，循环引用替换成 `[Circular]` */
function stringify(value: object): string {
  const seen = new WeakSet<object>();
  try {
    return JSON.stringify(value, (_key, item: unknown) => {
      if (typeof item === "object" && item !== null) {
        if (seen.has(item)) {
          return "[Circular]";
        }
        seen.add(item);
      }
      return item;
    });
  } catch {
    return String(value);
  }
}

async function send(command: string, message: string, source?: string): Promise<void> {
  try {
    await invoke(command, {message, source: source ?? null});
  } catch {
    // 后端不可用或命令被拒时保持沉默：
    // 原生 console 已经输出过，这里再打一次就会递归回本函数
  }
}

async function trace(message: string, source?: string): Promise<void> {
  await send("logger_trace", message, source);
}

async function debug(message: string, source?: string): Promise<void> {
  await send("logger_debug", message, source);
}

async function info(message: string, source?: string): Promise<void> {
  await send("logger_info", message, source);
}

async function warn(message: string, source?: string): Promise<void> {
  await send("logger_warn", message, source);
}

async function error(message: string, source?: string): Promise<void> {
  await send("logger_error", message, source);
}

/** 先转发，再交给原生，保证前端也有日志 */
function forward(
  write: (message: string, source?: string) => Promise<void>,
  args: unknown[],
  stack: string | undefined,
): void {
  void write(describe(args), parseSource(stack));
}

/**
 * 处理 Svelte 渲染异常与未捕获的 Promise 拒绝
 */
function installGlobalHandlers(): void {
  window.addEventListener("error", (event) => {
    // 资源加载失败不会冒泡到 window：这里只会收到真正的脚本异常
    console.error("[global] 未捕获异常：", event.error ?? event.message);
  });
  window.addEventListener("unhandledrejection", (event) => {
    console.error("[global] 未处理的 Promise 拒绝：", event.reason);
  });
}

/**
 * 拦截 `console.*` 并转发到后端，原生输出保留
 *
 * `assert` / `table` / `group` 等暂不接管
 */
export function installConsoleBridge(): void {
  if (installed) {
    return;
  }
  installed = true;

  const native = {
    trace: console.trace.bind(console),
    debug: console.debug.bind(console),
    info: console.info.bind(console),
    log: console.log.bind(console),
    warn: console.warn.bind(console),
    error: console.error.bind(console),
  };

  console.trace = (...args: unknown[]) => {
    const stack = new Error().stack;
    forward(trace, args, stack);
    native.trace(...args);
  };
  console.debug = (...args: unknown[]) => {
    const stack = new Error().stack;
    forward(debug, args, stack);
    native.debug(...args);
  };
  console.info = (...args: unknown[]) => {
    const stack = new Error().stack;
    forward(info, args, stack);
    native.info(...args);
  };
  console.log = (...args: unknown[]) => {
    const stack = new Error().stack;
    forward(info, args, stack);
    native.log(...args);
  };
  console.warn = (...args: unknown[]) => {
    const stack = new Error().stack;
    forward(warn, args, stack);
    native.warn(...args);
  };
  console.error = (...args: unknown[]) => {
    const stack = new Error().stack;
    forward(error, args, stack);
    native.error(...args);
  };

  installGlobalHandlers();
}
