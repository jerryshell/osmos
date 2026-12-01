import { execFile } from "node:child_process";
import { existsSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const run = promisify(execFile);
const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "..", "dist");
const binary = path.resolve(here, "..", "node_modules", ".bin", "agent-browser");
const port = 4173;
const seconds = Number(process.env.VERIFY_SECONDS || 60);
const chrome =
  process.env.CHROME_PATH ||
  (existsSync("/usr/bin/google-chrome") ? "/usr/bin/google-chrome" : undefined);
const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".json": "application/json",
};

const resolveFile = (pathname) => {
  let file = path.join(root, decodeURIComponent(pathname));
  if (file.endsWith("/")) file = path.join(file, "index.html");
  return file.startsWith(root) ? file : null;
};

const sendFile = async (response, file) => {
  try {
    const body = await readFile(file);
    response.writeHead(200, {
      "content-type": types[path.extname(file)] ?? "application/octet-stream",
      "cache-control": "no-store",
    });
    response.end(body);
  } catch {
    const body = await readFile(path.join(root, "index.html"));
    response.writeHead(200, { "content-type": types[".html"] });
    response.end(body);
  }
};

const server = createServer(async (request, response) => {
  const url = new URL(request.url ?? "/", `http://127.0.0.1:${port}`);
  const file = resolveFile(url.pathname);
  if (!file) {
    response.writeHead(403);
    response.end();
    return;
  }
  await sendFile(response, file);
});

await new Promise((resolve) => server.listen(port, "127.0.0.1", resolve));

const env = {
  ...process.env,
  ...(chrome ? { AGENT_BROWSER_EXECUTABLE_PATH: chrome } : {}),
};
const base = `http://127.0.0.1:${port}`;
let sessions = 0;

async function command(session, args) {
  const { stdout } = await run(
    binary,
    ["--session", session, "--json", "--args", "--no-sandbox,--disable-dev-shm-usage", ...args],
    { env, maxBuffer: 16 * 1024 * 1024, timeout: 120_000 },
  );
  const payload = JSON.parse(stdout);
  if (!payload.success) {
    throw new Error(`agent-browser ${args[0]} failed: ${JSON.stringify(payload.error)}`);
  }
  return payload.data;
}

const evaluate = (session, script) =>
  command(session, ["eval", script]).then((data) => data.result);
const close = (session) => command(session, ["close"]).catch(() => {});

async function open(session, width, height, url) {
  await command(session, ["set", "viewport", String(width), String(height)]);
  await command(session, ["open", url]);
}

async function collectErrors(session) {
  const pageErrors = (await command(session, ["errors"])).errors;
  const consoleErrors = (await command(session, ["console"])).messages.filter(
    (message) => message.type === "error",
  );
  return { pageErrors, consoleErrors, errors: [...pageErrors, ...consoleErrors] };
}

const hudValues =
  "[...document.querySelectorAll('#hud .stats dd')].map((node) => node.textContent)";

const smallButtons = `[...document.querySelectorAll('button')]
  .map((button) => {
    const rect = button.getBoundingClientRect();
    return { text: button.textContent?.trim(), width: rect.width, height: rect.height };
  })
  .filter((button) => button.width < 44 || button.height < 44)`;

const measure = (durationMs) => `new Promise((resolve) => {
  const read = () => [...document.querySelectorAll('#hud .stats dd')].map((node) => node.textContent);
  const start = read();
  const frames = [];
  let previous = performance.now();
  const started = previous;
  const tick = (now) => {
    if (now - started >= ${durationMs}) {
      const sorted = [...frames].sort((a, b) => a - b);
      const percentile = (value) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * value))] ?? 0;
      const memory = performance.memory ? performance.memory.usedJSHeapSize : null;
      resolve({
        frames: frames.length,
        fps: frames.length / (${durationMs} / 1000),
        frameP50: percentile(0.5),
        frameP95: percentile(0.95),
        start,
        end: read(),
        perf: window.__perf ? window.__perf() : null,
        memory
      });
      return;
    }
    frames.push(now - previous);
    previous = now;
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
})`;

if (process.env.VERIFY_INTERACTIONS === "1") {
  const session = `osmos-verify-${process.pid}-${(sessions += 1)}`;
  try {
    await open(session, 390, 844, `${base}/?seed=123`);
    await command(session, ["wait", "800"]);
    await command(session, [
      "wait",
      "--fn",
      "document.querySelector('#loading') === null && Number([...document.querySelectorAll('#hud .stats dd')][3].textContent.replace(/,/g, '')) > 0",
    ]);

    const before = await evaluate(session, hudValues);
    await command(session, ["find", "role", "button", "click", "--name", "Pause"]);
    const paused = await evaluate(
      session,
      "document.querySelector('#controls button').getAttribute('aria-pressed')",
    );
    await command(session, ["wait", "1200"]);
    const pausedTick = (await evaluate(session, hudValues))[3];
    await command(session, ["wait", "1200"]);
    const pausedTick2 = (await evaluate(session, hudValues))[3];

    await command(session, ["find", "role", "button", "click", "--name", "Resume"]);
    await command(session, ["find", "role", "button", "click", "--name", "4×"]);
    const speedPressed = await evaluate(
      session,
      "document.querySelectorAll('#controls button')[3].getAttribute('aria-pressed')",
    );

    await command(session, ["find", "role", "button", "click", "--name", "How it works"]);
    await command(session, ["wait", "700"]);
    const helpTitle = await evaluate(
      session,
      "document.querySelector('[data-slot=\"dialog-title\"]')?.textContent ?? null",
    );
    await command(session, ["press", "Escape"]);
    await command(session, ["wait", "300"]);
    const helpClosed = await evaluate(
      session,
      "document.querySelector('[data-slot=\"dialog-content\"]') === null",
    );

    const seedBefore = await evaluate(session, "new URL(location.href).searchParams.get('seed')");
    await command(session, ["find", "role", "button", "click", "--name", "Reset"]);
    await command(session, ["wait", "300"]);
    const seedAfter = await evaluate(session, "new URL(location.href).searchParams.get('seed')");

    await command(session, ["find", "role", "button", "click", "--name", "Switch to Chinese"]);
    await command(session, ["wait", "300"]);
    const zhLang = await evaluate(session, "document.documentElement.lang");
    const zhPopulation = await evaluate(
      session,
      "document.querySelector('#hud .stats dt').textContent",
    );
    const zhUrl = await evaluate(session, "location.href");

    await command(session, ["find", "role", "button", "click", "--name", "切换到英文"]);
    await command(session, ["wait", "300"]);
    const enLang = await evaluate(session, "document.documentElement.lang");
    const enPopulation = await evaluate(
      session,
      "document.querySelector('#hud .stats dt').textContent",
    );
    const enUrl = await evaluate(session, "location.href");

    const buttons = await evaluate(session, smallButtons);
    const failures = await collectErrors(session);

    console.log(
      JSON.stringify({
        case: "interactions",
        browser: chrome ? "chrome" : "bundled",
        before,
        paused,
        pausedTick,
        pausedTick2,
        speedPressed,
        helpTitle,
        helpClosed,
        seedBefore,
        seedAfter,
        zhLang,
        zhPopulation,
        zhUrl,
        enLang,
        enPopulation,
        enUrl,
        smallButtons: buttons,
        ...failures,
      }),
    );
  } finally {
    await close(session);
    await new Promise((resolve) => server.close(resolve));
  }
  process.exit(0);
}

const cases = [
  { name: "desktop-1x", viewport: { width: 1280, height: 800 }, speed: "1×" },
  { name: "desktop-4x", viewport: { width: 1280, height: 800 }, speed: "4×" },
  { name: "mobile-1x", viewport: { width: 390, height: 844 }, speed: "1×" },
  { name: "mobile-4x", viewport: { width: 390, height: 844 }, speed: "4×" },
];

const only = process.env.VERIFY_CASE;
const selected = only ? cases.filter((item) => item.name === only) : cases;
if (selected.length === 0) {
  throw new Error(`unknown VERIFY_CASE: ${only}`);
}

for (const item of selected) {
  const session = `osmos-verify-${process.pid}-${(sessions += 1)}`;
  try {
    await open(session, item.viewport.width, item.viewport.height, `${base}/?seed=42`);
    await command(session, ["wait", "400"]);
    await command(session, ["find", "role", "button", "click", "--name", item.speed]);
    await command(session, ["wait", "300"]);
    const result = await evaluate(session, measure(seconds * 1000));
    const buttons = await evaluate(session, smallButtons);
    const failures = await collectErrors(session);
    console.log(
      JSON.stringify({
        case: item.name,
        browser: chrome ? "chrome" : "bundled",
        durationSeconds: seconds,
        ...result,
        smallButtons: buttons,
        ...failures,
      }),
    );
  } finally {
    await close(session);
  }
}

await new Promise((resolve) => server.close(resolve));
