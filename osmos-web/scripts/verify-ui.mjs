import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium, firefox, webkit } from "playwright";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "dist");
const port = 4173;
const seconds = Number(process.env.VERIFY_SECONDS || 60);
const types = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".wasm": "application/wasm",
  ".svg": "image/svg+xml",
  ".json": "application/json"
};

const server = createServer(async (request, response) => {
  const url = new URL(request.url ?? "/", `http://127.0.0.1:${port}`);
  let file = path.join(root, decodeURIComponent(url.pathname));
  if (file.endsWith("/")) file = path.join(file, "index.html");
  if (!file.startsWith(root)) {
    response.writeHead(403);
    response.end();
    return;
  }

  try {
    const body = await readFile(file);
    response.writeHead(200, {
      "content-type": types[path.extname(file)] ?? "application/octet-stream",
      "cache-control": "no-store"
    });
    response.end(body);
  } catch {
    const body = await readFile(path.join(root, "index.html"));
    response.writeHead(200, { "content-type": types[".html"] });
    response.end(body);
  }
});

await new Promise((resolve) => server.listen(port, "127.0.0.1", resolve));

const browserName = process.env.VERIFY_BROWSER || "chromium";
const browserType = { chromium, firefox, webkit }[browserName];
if (!browserType) {
  throw new Error(`unknown VERIFY_BROWSER: ${browserName}`);
}
const browser = await browserType.launch({
  headless: true,
  ...(browserName === "chromium"
    ? {
        executablePath: process.env.CHROME_PATH || undefined,
        args: ["--no-sandbox", "--disable-dev-shm-usage"]
      }
    : {})
});

const readHud = () =>
  [...document.querySelectorAll("#hud .stats dd")].map((node) => node.textContent ?? "");

if (process.env.VERIFY_INTERACTIONS === "1") {
  const errors = [];
  const page = await browser.newPage({ viewport: { width: 390, height: 844 } });
  page.on("pageerror", (error) => errors.push(String(error)));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  await page.goto(`http://127.0.0.1:${port}/?seed=123`, { waitUntil: "networkidle" });
  await page.waitForTimeout(600);

  const before = await page.evaluate(readHud);
  await page.getByRole("button", { name: "Pause" }).click();
  const paused = await page.getByRole("button", { name: "Resume" }).getAttribute("aria-pressed");
  await page.waitForTimeout(400);
  const pausedTick = (await page.evaluate(readHud))[3];
  await page.getByRole("button", { name: "Resume" }).click();

  await page.getByRole("button", { name: "4×" }).click();
  const speedPressed = await page.getByRole("button", { name: "4×" }).getAttribute("aria-pressed");

  const seedBefore = new URL(page.url()).searchParams.get("seed");
  await page.getByRole("button", { name: "Reset" }).click();
  await page.waitForTimeout(200);
  const seedAfter = new URL(page.url()).searchParams.get("seed");

  await page.getByRole("button", { name: "Switch to Chinese" }).click();
  const zhLang = await page.evaluate(() => document.documentElement.lang);
  const zhPopulation = await page.locator("#hud .stats dt").first().textContent();
  const zhUrl = page.url();
  await page.getByRole("button", { name: "切换到英文" }).click();
  const enLang = await page.evaluate(() => document.documentElement.lang);
  const enPopulation = await page.locator("#hud .stats dt").first().textContent();
  const enUrl = page.url();

  const smallButtons = await page.evaluate(() =>
    [...document.querySelectorAll("button")]
      .map((button) => {
        const rect = button.getBoundingClientRect();
        return { text: button.textContent?.trim(), width: rect.width, height: rect.height };
      })
      .filter((button) => button.width < 44 || button.height < 44)
  );

  const reducedErrors = [];
  const reduced = await browser.newPage({ viewport: { width: 390, height: 844 } });
  reduced.on("pageerror", (error) => reducedErrors.push(String(error)));
  await reduced.emulateMedia({ reducedMotion: "reduce" });
  await reduced.goto(`http://127.0.0.1:${port}/?seed=123`, { waitUntil: "networkidle" });
  await reduced.waitForTimeout(400);
  const reducedPaused = await reduced.getByRole("button", { name: "Pause" }).getAttribute("aria-pressed");

  console.log(
    JSON.stringify({
      case: "interactions",
      before,
      paused,
      pausedTick,
      speedPressed,
      seedBefore,
      seedAfter,
      zhLang,
      zhPopulation,
      zhUrl,
      enLang,
      enPopulation,
      enUrl,
      smallButtons,
      reducedPaused,
      errors,
      reducedErrors
    })
  );
  await page.close();
  await reduced.close();
  await browser.close();
  await new Promise((resolve) => server.close(resolve));
  process.exit(0);
}

const cases = [
  { name: "desktop-1x", viewport: { width: 1280, height: 800 }, speed: 1 },
  { name: "desktop-4x", viewport: { width: 1280, height: 800 }, speed: 4 },
  { name: "mobile-1x", viewport: { width: 390, height: 844 }, speed: 1 },
  { name: "mobile-4x", viewport: { width: 390, height: 844 }, speed: 4 }
];

const only = process.env.VERIFY_CASE;
const selectedCases = only ? cases.filter((item) => item.name === only) : cases;
if (selectedCases.length === 0) {
  throw new Error(`unknown VERIFY_CASE: ${only}`);
}

for (const item of selectedCases) {
  const page = await browser.newPage({ viewport: item.viewport, deviceScaleFactor: 1 });
  const errors = [];
  page.on("pageerror", (error) => errors.push(String(error)));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });

  await page.addInitScript(() => {
    window.__longTasks = [];
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) window.__longTasks.push(entry.duration);
    }).observe({ entryTypes: ["longtask"] });
  });
  await page.goto(`http://127.0.0.1:${port}/?seed=42`, { waitUntil: "networkidle" });
  await page.getByRole("button", { name: `${item.speed}×` }).click();
  await page.waitForTimeout(300);

  const memoryStart = await page.evaluate(() => {
    const memory = performance.memory;
    return memory ? memory.usedJSHeapSize : null;
  });
  await page.evaluate(() => {
    window.__longTasks = [];
  });

  const smallButtons = await page.evaluate(() =>
    [...document.querySelectorAll("button")]
      .map((button) => {
        const rect = button.getBoundingClientRect();
        return { text: button.textContent?.trim(), width: rect.width, height: rect.height };
      })
      .filter((button) => button.width < 44 || button.height < 44)
  );

  const result = await page.evaluate(
    async ({ durationMs }) => {
      const start = [...document.querySelectorAll("#hud .stats dd")].map(
        (node) => node.textContent ?? ""
      );
      const frames = [];
      let previous = performance.now();
      const started = previous;

      await new Promise((resolve) => {
        const tick = (now) => {
          if (now - started >= durationMs) {
            resolve();
            return;
          }
          frames.push(now - previous);
          previous = now;
          requestAnimationFrame(tick);
        };
        requestAnimationFrame(tick);
      });

      const sorted = [...frames].sort((a, b) => a - b);
      const percentile = (value) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * value))] ?? 0;
      const end = [...document.querySelectorAll("#hud .stats dd")].map(
        (node) => node.textContent ?? ""
      );
      const perf = window.__perf?.() ?? null;
      const longTasks = window.__longTasks?.length ?? 0;

      return {
        durationSeconds: durationMs / 1000,
        frames: frames.length,
        fps: frames.length / (durationMs / 1000),
        frameP50: percentile(0.5),
        frameP95: percentile(0.95),
        start,
        end,
        perf,
        longTasks
      };
    },
    { durationMs: seconds * 1000 }
  );

  const memoryEnd = await page.evaluate(() => {
    const memory = performance.memory;
    return memory ? memory.usedJSHeapSize : null;
  });
  console.log(
    JSON.stringify({
      case: item.name,
      browser: browserName,
      memoryStart,
      memoryEnd,
      ...result,
      smallButtons,
      errors
    })
  );

  await page.close();
}

await browser.close();
await new Promise((resolve) => server.close(resolve));
