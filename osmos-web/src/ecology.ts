import { createSignal } from "solid-js";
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
  bonds: number;
  kills: number;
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
  bonds: number;
  x: number;
  y: number;
  vx: number;
  vy: number;
};

type Ecology = {
  stats: Accessor<Stats>;
  detail: Accessor<Detail | null>;
  selected: Accessor<number | null>;
  ready: Accessor<boolean>;
  error: Accessor<string | null>;
  start: (canvas: HTMLCanvasElement, host: HTMLElement) => () => void;
  pick: (clientX: number, clientY: number) => number | null;
  select: Setter<number | null>;
  reset: () => void;
};

type Options = {
  seed: Accessor<number>;
  paused: Accessor<boolean>;
  speed: Accessor<number>;
};

type Buffers = {
  count: number;
  ids: Uint32Array;
  xs: Float32Array;
  ys: Float32Array;
  energy: Float32Array;
  size: Float32Array;
  hue: Float32Array;
  ages: Float32Array;
  field: Uint8Array;
  bondCount: number;
  bondA: Uint32Array;
  bondB: Uint32Array;
  flash: Uint8Array;
  feedCount: number;
  feeds: Float32Array;
};

const STATS_EVERY = 8;
const MAX_BONDS = 3;
const PICK_RADIUS = 0.03;
const WARMUP_CHUNK = 120;
const MAX_WARMUP = 200_000;

const emptyStats = (): Stats => ({
  tick: 0,
  population: 0,
  births: 0,
  deaths: 0,
  fieldEnergy: 0,
  particleEnergy: 0,
  meanEnergy: 0,
  meanAge: 0,
  maxAge: 0,
  bonds: 0,
  kills: 0,
});

const readWarmup = (): number => {
  const value = new URLSearchParams(window.location.search).get("warmup");
  const parsed = value ? Number.parseInt(value, 10) : 0;
  if (!Number.isFinite(parsed)) return 0;
  return Math.min(Math.max(parsed, 0), MAX_WARMUP);
};

const wrap = (value: number): number => {
  if (value > 0.5) return value - 1;
  if (value < -0.5) return value + 1;
  return value;
};

const createBuffers = (sim: osmos.Engine): Buffers => {
  const capacity = sim.capacity();
  return {
    count: 0,
    ids: new Uint32Array(capacity),
    xs: new Float32Array(capacity),
    ys: new Float32Array(capacity),
    energy: new Float32Array(capacity),
    size: new Float32Array(capacity),
    hue: new Float32Array(capacity),
    ages: new Float32Array(capacity),
    field: new Uint8Array(sim.field_side() * sim.field_side()),
    bondCount: 0,
    bondA: new Uint32Array(capacity * MAX_BONDS),
    bondB: new Uint32Array(capacity * MAX_BONDS),
    flash: new Uint8Array(capacity),
    feedCount: 0,
    feeds: new Float32Array(96 * 5),
  };
};

const snapshotOf = (buffers: Buffers): Snapshot => ({
  count: buffers.count,
  ids: buffers.ids,
  xs: buffers.xs,
  ys: buffers.ys,
  energy: buffers.energy,
  size: buffers.size,
  hue: buffers.hue,
  bondCount: buffers.bondCount,
  bondA: buffers.bondA,
  bondB: buffers.bondB,
  flash: buffers.flash,
  feedCount: buffers.feedCount,
  feeds: buffers.feeds,
});

const copyFrame = (sim: osmos.Engine, buffers: Buffers): void => {
  buffers.count = sim.copy_particles(
    buffers.ids,
    buffers.xs,
    buffers.ys,
    buffers.energy,
    buffers.size,
    buffers.hue,
    buffers.ages,
  );
  sim.copy_field(buffers.field);
  buffers.bondCount = sim.copy_bonds(buffers.bondA, buffers.bondB);
  sim.copy_flash(buffers.flash);
  buffers.feedCount = sim.copy_feeds(buffers.feeds);
};

const createPicker =
  (view: EcologyView, buffers: Buffers) => (clientX: number, clientY: number) => {
    const point = view.toWorld(clientX, clientY);
    let best = -1;
    let bestDistance = PICK_RADIUS * PICK_RADIUS;
    for (let index = 0; index < buffers.count; index += 1) {
      const dx = wrap(buffers.xs[index] - point.x);
      const dy = wrap(buffers.ys[index] - point.y);
      const distance = dx * dx + dy * dy;
      if (distance < bestDistance) {
        bestDistance = distance;
        best = index;
      }
    }
    return best >= 0 ? buffers.ids[best] : null;
  };

const createClock = (sim: osmos.Engine) => {
  let stepMs = 0;
  let stepCount = 0;
  (window as unknown as Record<string, unknown>).__perf = () => ({
    avgStepMs: stepCount > 0 ? stepMs / stepCount : 0,
    tick: sim.stats().tick,
  });
  return (steps: number, run: () => void) => {
    const started = performance.now();
    run();
    stepMs += performance.now() - started;
    stepCount += steps;
  };
};

const advance = (
  sim: osmos.Engine,
  options: Options,
  clock: ReturnType<typeof createClock>,
  state: { warmup: number },
): void => {
  if (state.warmup > 0) {
    const chunk = Math.min(WARMUP_CHUNK, state.warmup);
    clock(chunk, () => sim.step(chunk));
    state.warmup -= chunk;
    return;
  }
  if (options.paused()) return;
  const speed = options.speed();
  clock(speed, () => sim.step(speed));
};

const publish = (
  sim: osmos.Engine,
  id: number | null,
  setStats: Setter<Stats>,
  setDetail: Setter<Detail | null>,
  setSelected: Setter<number | null>,
): void => {
  setStats(sim.stats() as Stats);
  if (id === null) return;
  const detail = sim.inspect(id) as Detail | null;
  setDetail(detail);
  if (detail === null) setSelected(null);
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
  let picker: ((clientX: number, clientY: number) => number | null) | null = null;

  const start = (canvas: HTMLCanvasElement, host: HTMLElement) => {
    let raf = 0;
    let frame = 0;
    let disposed = false;

    const boot = async () => {
      try {
        const sim = new osmos.Engine(options.seed());
        const renderer = await EcologyView.create(canvas, host, sim.field_side());
        if (disposed) {
          renderer.destroy();
          sim.free();
          return;
        }

        const buffers = createBuffers(sim);
        const clock = createClock(sim);
        const state = { warmup: readWarmup() };
        picker = createPicker(renderer, buffers);

        const loop = () => {
          raf = requestAnimationFrame(loop);
          advance(sim, options, clock, state);
          copyFrame(sim, buffers);
          renderer.update(buffers.field, snapshotOf(buffers));
          const id = selected();
          renderer.select(snapshotOf(buffers), id);
          frame += 1;
          if (frame % STATS_EVERY === 0) publish(sim, id, setStats, setDetail, setSelected);
        };

        engine = sim;
        view = renderer;
        setReady(true);
        raf = requestAnimationFrame(loop);
      } catch (cause) {
        setError(String(cause));
      }
    };

    void boot();

    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      view?.destroy();
      engine?.free();
      view = null;
      engine = null;
    };
  };

  const reset = () => {
    engine?.reset(options.seed());
    setSelected(null);
    setDetail(null);
    if (engine) setStats(engine.stats() as Stats);
  };

  const pick = (clientX: number, clientY: number) => picker?.(clientX, clientY) ?? null;

  return { stats, detail, selected, ready, error, start, pick, select: setSelected, reset };
}
