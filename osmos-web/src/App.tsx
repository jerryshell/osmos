import { Show, createEffect, createSignal, onCleanup, onMount } from "solid-js";
import * as osmos from "../osmos-wasm";
import { EcologyView, type Snapshot } from "./renderer";
import {
  localeTag,
  messages,
  persistLocale,
  readLocale,
  type Locale,
  type MessageKey
} from "./i18n";

type Stats = {
  tick: number;
  population: number;
  births: number;
  deaths: number;
  fieldEnergy: number;
  particleEnergy: number;
  meanEnergy: number;
  meanAge: number;
  maxAge: number;
};

type Detail = {
  id: number;
  energy: number;
  age: number;
  hue: number;
  size: number;
  metabolism: number;
  mutation: number;
  split: number;
  thrust: number;
  gate: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
};

const SPEEDS = [1, 2, 4] as const;
const STATS_EVERY = 8;

const readWarmup = (): number => {
  const value = new URLSearchParams(window.location.search).get("warmup");
  const parsed = value ? Number.parseInt(value, 10) : 0;
  return Number.isFinite(parsed) ? Math.min(Math.max(parsed, 0), 200_000) : 0;
};

const readSeed = (): number => {
  const value = new URLSearchParams(window.location.search).get("seed");
  const parsed = value ? Number.parseInt(value, 10) : Number.NaN;
  return Number.isFinite(parsed) ? parsed >>> 0 : Date.now() >>> 0;
};

const wrap = (value: number): number => {
  if (value > 0.5) return value - 1;
  if (value < -0.5) return value + 1;
  return value;
};

const emptyStats = (): Stats => ({
  tick: 0,
  population: 0,
  births: 0,
  deaths: 0,
  fieldEnergy: 0,
  particleEnergy: 0,
  meanEnergy: 0,
  meanAge: 0,
  maxAge: 0
});

const App = () => {
  const refs: { canvas?: HTMLCanvasElement; host?: HTMLDivElement } = {};
  let resetEngine: (() => void) | null = null;

  const [locale, setLocale] = createSignal<Locale>(readLocale());
  const [paused, setPaused] = createSignal(false);
  const [speed, setSpeed] = createSignal<number>(1);
  const [seed, setSeed] = createSignal(readSeed());
  const [stats, setStats] = createSignal<Stats>(emptyStats());
  const [selectedId, setSelectedId] = createSignal<number | null>(null);
  const [detail, setDetail] = createSignal<Detail | null>(null);
  const [error, setError] = createSignal<string | null>(null);

  const t = (key: MessageKey) => messages[locale()][key];

  const format = (value: number, digits = 0) =>
    value.toLocaleString(locale(), {
      maximumFractionDigits: digits,
      minimumFractionDigits: digits
    });

  createEffect(() => {
    document.documentElement.lang = localeTag(locale());
    document.title = t("documentTitle");
    const url = new URL(window.location.href);
    url.searchParams.set("seed", String(seed()));
    url.searchParams.set("lang", locale());
    window.history.replaceState(null, "", url);
    persistLocale(locale());
  });

  onMount(() => {
    const canvasElement = refs.canvas;
    const hostElement = refs.host;
    if (!canvasElement || !hostElement) return;
    let disposed = false;
    let raf = 0;
    let frame = 0;
    let removePointer = () => {};
    let removeKey = () => {};
    let engine: osmos.Engine | null = null;
    let view: EcologyView | null = null;

    const boot = async () => {
      try {
        const sim = new osmos.Engine(seed());
        engine = sim;
        const capacity = sim.capacity();
        const fieldSide = sim.field_side();
        const renderer = await EcologyView.create(canvasElement, hostElement, fieldSide);
        view = renderer;
        if (disposed) return;

        const ids = new Uint32Array(capacity);
        const xs = new Float32Array(capacity);
        const ys = new Float32Array(capacity);
        const energy = new Float32Array(capacity);
        const size = new Float32Array(capacity);
        const hue = new Float32Array(capacity);
        const ages = new Float32Array(capacity);
        const field = new Uint8Array(fieldSide * fieldSide);
        let count = 0;

        const snapshot = (): Snapshot => ({ count, ids, xs, ys, energy, size, hue });

        const pick = (clientX: number, clientY: number): number | null => {
          const point = renderer.toWorld(clientX, clientY);
          let best = -1;
          let bestDistance = 0.03 * 0.03;
          for (let index = 0; index < count; index += 1) {
            const dx = wrap(xs[index] - point.x);
            const dy = wrap(ys[index] - point.y);
            const distance = dx * dx + dy * dy;
            if (distance < bestDistance) {
              bestDistance = distance;
              best = index;
            }
          }
          return best >= 0 ? ids[best] : null;
        };

        const onPointerDown = (event: PointerEvent) => {
          const id = pick(event.clientX, event.clientY);
          setSelectedId(id);
          if (id === null) setDetail(null);
        };
        canvasElement.addEventListener("pointerdown", onPointerDown);
        removePointer = () =>
          canvasElement.removeEventListener("pointerdown", onPointerDown);

        const onKeyDown = (event: KeyboardEvent) => {
          if (event.code === "Space") {
            event.preventDefault();
            setPaused((value) => !value);
          }
        };
        window.addEventListener("keydown", onKeyDown);
        removeKey = () => window.removeEventListener("keydown", onKeyDown);

        let warmupRemaining = readWarmup();
        let stepMs = 0;
        let stepCount = 0;

        (window as unknown as Record<string, unknown>).__perf = () => ({
          avgStepMs: stepCount > 0 ? stepMs / stepCount : 0,
          warmupRemaining,
          tick: sim.stats().tick
        });

        resetEngine = () => {
          sim.reset(seed());
          setStats(sim.stats() as Stats);
          setSelectedId(null);
          setDetail(null);
        };

        const loop = () => {
          raf = requestAnimationFrame(loop);
          if (warmupRemaining > 0) {
            const chunk = Math.min(120, warmupRemaining);
            const started = performance.now();
            sim.step(chunk);
            stepMs += performance.now() - started;
            stepCount += chunk;
            warmupRemaining -= chunk;
          } else if (!paused()) {
            const started = performance.now();
            sim.step(speed());
            stepMs += performance.now() - started;
            stepCount += speed();
          }
          count = sim.copy_particles(ids, xs, ys, energy, size, hue, ages);
          sim.copy_field(field);
          renderer.update(field, snapshot());
          const id = selectedId();
          renderer.select(snapshot(), id);
          frame += 1;
          if (frame % STATS_EVERY === 0) {
            setStats(sim.stats() as Stats);
            if (id !== null) {
              const next = sim.inspect(id) as Detail | null;
              setDetail(next);
              if (!next) setSelectedId(null);
            }
          }
        };
        raf = requestAnimationFrame(loop);
      } catch (cause) {
        setError(String(cause));
      }
    };

    void boot();

    onCleanup(() => {
      disposed = true;
      cancelAnimationFrame(raf);
      removePointer();
      removeKey();
      view?.destroy();
      engine?.free();
    });
  });

  const reset = () => {
    setSeed(Date.now() >>> 0);
    resetEngine?.();
  };

  const toggleLocale = () => setLocale((value) => (value === "zh" ? "en" : "zh"));

  return (
    <div id="app">
      <div
        id="stage"
        ref={(element) => {
          refs.host = element;
        }}
      >
        <canvas
          ref={(element) => {
            refs.canvas = element;
          }}
          aria-label={t("canvasLabel")}
        />
      </div>

      <header id="hud">
        <div class="brand">
          <span class="brand-name">{t("brand")}</span>
          <span class="brand-tag">{t("tagline")}</span>
        </div>
        <dl class="stats">
          <div>
            <dt>{t("population")}</dt>
            <dd>{format(stats().population)}</dd>
          </div>
          <div>
            <dt>{t("births")}</dt>
            <dd>{format(stats().births)}</dd>
          </div>
          <div>
            <dt>{t("deaths")}</dt>
            <dd>{format(stats().deaths)}</dd>
          </div>
          <div>
            <dt>{t("tick")}</dt>
            <dd>{format(stats().tick)}</dd>
          </div>
          <div>
            <dt>{t("meanEnergy")}</dt>
            <dd>{format(stats().meanEnergy, 2)}</dd>
          </div>
          <div>
            <dt>{t("seed")}</dt>
            <dd>{format(seed())}</dd>
          </div>
        </dl>
      </header>

      <Show when={detail()}>
        {(cell) => (
          <aside id="inspector" aria-label={t("inspector")}>
            <header>
              <span>
                {t("inspector")} #{format(cell().id)}
              </span>
              <button
                type="button"
                class="icon"
                aria-label={t("close")}
                onClick={() => {
                  setSelectedId(null);
                  setDetail(null);
                }}
              >
                ×
              </button>
            </header>
            <dl>
              <div>
                <dt>{t("cellEnergy")}</dt>
                <dd>{format(cell().energy, 2)}</dd>
              </div>
              <div>
                <dt>{t("cellAge")}</dt>
                <dd>{format(cell().age)}</dd>
              </div>
              <div>
                <dt>{t("cellHue")}</dt>
                <dd>{format(cell().hue * 360)}°</dd>
              </div>
              <div>
                <dt>{t("cellMetabolism")}</dt>
                <dd>{format(cell().metabolism, 2)}</dd>
              </div>
              <div>
                <dt>{t("cellMutation")}</dt>
                <dd>{format(cell().mutation, 3)}</dd>
              </div>
              <div>
                <dt>{t("cellSplit")}</dt>
                <dd>{format(cell().split, 2)}</dd>
              </div>
              <div>
                <dt>{t("cellThrust")}</dt>
                <dd>{format(cell().thrust, 2)}</dd>
              </div>
              <div>
                <dt>{t("cellIntake")}</dt>
                <dd>{format(cell().gate, 2)}</dd>
              </div>
            </dl>
          </aside>
        )}
      </Show>

      <p id="caption">{t("caption")}</p>

      <footer id="controls">
        <button
          type="button"
          class="primary"
          aria-pressed={paused()}
          onClick={() => setPaused((value) => !value)}
        >
          {paused() ? t("resume") : t("pause")}
        </button>
        <div class="speeds" role="group" aria-label={t("speedGroup")}>
          {SPEEDS.map((value) => (
            <button
              type="button"
              aria-pressed={speed() === value}
              onClick={() => setSpeed(value)}
            >
              {value}×
            </button>
          ))}
        </div>
        <button type="button" onClick={reset}>
          {t("reset")}
        </button>
        <button
          type="button"
          aria-label={locale() === "zh" ? t("switchToEnglish") : t("switchToChinese")}
          onClick={toggleLocale}
        >
          {locale() === "zh" ? t("languageEnglish") : t("languageChinese")}
        </button>
      </footer>

      <p id="hint">{t("hint")}</p>

      <Show when={error()}>
        <div id="error" role="alert">
          <h1>{t("errorTitle")}</h1>
          <p>{t("errorMessage")}</p>
          <button type="button" onClick={() => window.location.reload()}>
            {t("retry")}
          </button>
        </div>
      </Show>
    </div>
  );
};

export default App;
