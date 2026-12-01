import { batch, createSignal, onCleanup } from "solid-js";
import type { Accessor, Setter } from "solid-js";
import * as osmos from "../osmos-wasm";
import { EcologyView, type Snapshot } from "./renderer";

export type Stats = {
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

export type Detail = {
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

export type Ecology = {
  stats: Accessor<Stats>;
  detail: Accessor<Detail | null>;
  selected: Accessor<number | null>;
  ready: Accessor<boolean>;
  error: Accessor<string | null>;
  start: (canvas: HTMLCanvasElement, host: HTMLElement) => void;
  pick: (clientX: number, clientY: number) => number | null;
  select: Setter<number | null>;
  reset: () => void;
};

const STATS_EVERY = 8;
const PICK_RADIUS = 0.03;
const WARMUP_CHUNK = 120;

const readWarmup = (): number => {
  const value = new URLSearchParams(window.location.search).get("warmup");
  const parsed = value ? Number.parseInt(value, 10) : 0;
  return Number.isFinite(parsed) ? Math.min(Math.max(parsed, 0), 200_000) : 0;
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

const wrap = (value: number): number => {
  if (value > 0.5) return value - 1;
  if (value < -0.5) return value + 1;
  return value;
};

type Options = {
  seed: Accessor<number>;
  paused: Accessor<boolean>;
  speed: Accessor<number>;
};

/**
 * 把引擎、渲染器、帧循环和选择状态收进一个自定义 primitive。
 * 必须在组件所有者内调用，清理函数随所有者释放。
 */
export function createEcology(options: Options): Ecology {
  const [stats, setStats] = createSignal<Stats>(emptyStats());
  const [detail, setDetail] = createSignal<Detail | null>(null);
  const [selected, setSelected] = createSignal<number | null>(null);
  const [ready, setReady] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);

  let engine: osmos.Engine | null = null;
  let view: EcologyView | null = null;
  let count = 0;
  let ids = new Uint32Array(0);
  let xs = new Float32Array(0);
  let ys = new Float32Array(0);
  let energy = new Float32Array(0);
  let size = new Float32Array(0);
  let hue = new Float32Array(0);
  let ages = new Float32Array(0);
  let picker: ((clientX: number, clientY: number) => number | null) | null = null;

  const snapshot = (): Snapshot => ({ count, ids, xs, ys, energy, size, hue });

  const start = (canvas: HTMLCanvasElement, host: HTMLElement) => {
    let raf = 0;
    let disposed = false;
    let frame = 0;

    const boot = async () => {
      try {
        const sim = new osmos.Engine(options.seed());
        const renderer = await EcologyView.create(canvas, host, sim.field_side());
        if (disposed) {
          renderer.destroy();
          sim.free();
          return;
        }

        const capacity = sim.capacity();
        ids = new Uint32Array(capacity);
        xs = new Float32Array(capacity);
        ys = new Float32Array(capacity);
        energy = new Float32Array(capacity);
        size = new Float32Array(capacity);
        hue = new Float32Array(capacity);
        ages = new Float32Array(capacity);
        const field = new Uint8Array(sim.field_side() * sim.field_side());

        picker = (clientX, clientY) => {
          const point = renderer.toWorld(clientX, clientY);
          let best = -1;
          let bestDistance = PICK_RADIUS * PICK_RADIUS;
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

        let stepMs = 0;
        let stepCount = 0;
        let warmup = readWarmup();
        (
          window as unknown as Record<string, unknown>
        ).__perf = () => ({
          avgStepMs: stepCount > 0 ? stepMs / stepCount : 0,
          tick: sim.stats().tick
        });

        const loop = () => {
          raf = requestAnimationFrame(loop);
          if (warmup > 0) {
            const chunk = Math.min(WARMUP_CHUNK, warmup);
            const started = performance.now();
            sim.step(chunk);
            stepMs += performance.now() - started;
            stepCount += chunk;
            warmup -= chunk;
          } else if (!options.paused()) {
            const started = performance.now();
            sim.step(options.speed());
            stepMs += performance.now() - started;
            stepCount += options.speed();
          }
          count = sim.copy_particles(ids, xs, ys, energy, size, hue, ages);
          sim.copy_field(field);
          renderer.update(field, snapshot());
          const id = selected();
          renderer.select(snapshot(), id);
          frame += 1;
          if (frame % STATS_EVERY === 0) {
            const next = sim.stats() as Stats;
            const nextDetail = id === null ? null : (sim.inspect(id) as Detail | null);
            batch(() => {
              setStats(next);
              setDetail(nextDetail);
              if (id !== null && nextDetail === null) setSelected(null);
            });
          }
        };

        engine = sim;
        view = renderer;
        setReady(true);
        raf = requestAnimationFrame(loop);
      } catch (cause) {
        setError(String(cause));
      }
    };

    onCleanup(() => {
      disposed = true;
      cancelAnimationFrame(raf);
      view?.destroy();
      engine?.free();
      view = null;
      engine = null;
    });

    void boot();
  };

  const reset = () => {
    engine?.reset(options.seed());
    batch(() => {
      setSelected(null);
      setDetail(null);
      if (engine) setStats(engine.stats() as Stats);
    });
  };

  const pick = (clientX: number, clientY: number) => picker?.(clientX, clientY) ?? null;

  return { stats, detail, selected, ready, error, start, pick, select: setSelected, reset };
}
