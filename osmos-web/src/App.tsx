import { Show, createEffect, createSignal, onSettled } from "solid-js";
import type { Component } from "solid-js";
import { Controls } from "./components/Controls";
import { ErrorCard } from "./components/ErrorCard";
import { Hud } from "./components/Hud";
import { Inspector } from "./components/Inspector";
import { Stage } from "./components/Stage";
import { createEcology } from "./ecology";
import {
  localeTag,
  messages,
  persistLocale,
  readLocale,
  type Locale,
  type MessageKey,
} from "./i18n";

type HelpDialogModule = {
  HelpDialog: Component<{
    t: (key: MessageKey) => string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
  }>;
};

const readSeed = (): number => {
  const value = new URLSearchParams(window.location.search).get("seed");
  const parsed = value ? Number.parseInt(value, 10) : Number.NaN;
  return Number.isFinite(parsed) ? parsed >>> 0 : Date.now() >>> 0;
};

const App = () => {
  const refs: { canvas?: HTMLCanvasElement; host?: HTMLDivElement } = {};

  const [locale, setLocale] = createSignal<Locale>(readLocale());
  const [paused, setPaused] = createSignal(false);
  const [speed, setSpeed] = createSignal(1);
  const [seed, setSeed] = createSignal(readSeed());
  const [helpOpen, setHelpOpen] = createSignal(false);
  const [helpModule, setHelpModule] = createSignal<HelpDialogModule | null>(null);

  const ecology = createEcology({ seed, paused, speed });

  const t = (key: MessageKey) => messages[locale()][key];

  const format = (value: number, digits = 0) =>
    value.toLocaleString(locale(), {
      maximumFractionDigits: digits,
      minimumFractionDigits: digits,
    });

  createEffect(
    () => ({ current: locale(), value: seed() }),
    ({ current, value }) => {
      document.documentElement.lang = localeTag(current);
      document.title = messages[current].documentTitle;
      const url = new URL(window.location.href);
      url.searchParams.set("seed", String(value));
      url.searchParams.set("lang", current);
      window.history.replaceState(null, "", url);
      persistLocale(current);
    },
  );

  onSettled(() => {
    const canvas = refs.canvas;
    const host = refs.host;
    if (!canvas || !host) return;
    const stop = ecology.start(canvas, host);

    const onKeyDown = (event: KeyboardEvent) => {
      if (helpOpen()) return;
      if (event.key === "?") {
        event.preventDefault();
        openHelp();
        return;
      }
      if (event.code === "Space") {
        event.preventDefault();
        setPaused((value) => !value);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => {
      window.removeEventListener("keydown", onKeyDown);
      stop();
    };
  });

  const openHelp = () => {
    setHelpOpen(true);
    if (!helpModule()) {
      void import("./components/HelpDialog").then((module) => {
        setHelpModule(() => ({ HelpDialog: module.HelpDialog }));
      });
    }
  };

  const reset = () => {
    setSeed(Date.now() >>> 0);
    ecology.reset();
  };

  return (
    <div id="app">
      <Stage
        refs={refs}
        label={t("canvasLabel")}
        onPointerDown={(event) => ecology.select(ecology.pick(event.clientX, event.clientY))}
      />

      <Hud stats={ecology.stats} seed={seed} t={t} format={format} />

      <Show when={ecology.detail()}>
        {(cell) => (
          <Inspector detail={cell} t={t} format={format} onClose={() => ecology.select(null)} />
        )}
      </Show>

      <p id="caption">{t("caption")}</p>

      <Controls
        paused={paused}
        speed={speed}
        locale={locale}
        t={t}
        onTogglePause={() => setPaused((value) => !value)}
        onSpeed={setSpeed}
        onReset={reset}
        onToggleLocale={() => setLocale((value) => (value === "zh" ? "en" : "zh"))}
        onHelp={openHelp}
      />

      <Show when={helpModule()}>
        {(module) => {
          const Help = module().HelpDialog;
          return <Help t={t} open={helpOpen()} onOpenChange={setHelpOpen} />;
        }}
      </Show>

      <p id="hint">{t("hint")}</p>

      <Show when={!ecology.ready() && !ecology.error()}>
        <p id="loading">{t("loading")}</p>
      </Show>

      <Show when={ecology.error()}>
        <ErrorCard t={t} onRetry={() => window.location.reload()} />
      </Show>
    </div>
  );
};

export default App;
