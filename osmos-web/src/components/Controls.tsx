import { For } from "solid-js";
import type { Accessor } from "solid-js";
import type { MessageKey } from "../i18n";

const SPEEDS = [1, 2, 4] as const;

type Props = {
  paused: Accessor<boolean>;
  speed: Accessor<number>;
  locale: Accessor<string>;
  t: (key: MessageKey) => string;
  onTogglePause: () => void;
  onSpeed: (value: number) => void;
  onReset: () => void;
  onToggleLocale: () => void;
  onHelp: () => void;
};

export const Controls = (props: Props) => (
  <footer id="controls">
    <button
      type="button"
      class="primary"
      aria-pressed={props.paused() ? "true" : "false"}
      onClick={props.onTogglePause}
    >
      {props.paused() ? props.t("resume") : props.t("pause")}
    </button>
    <fieldset class="speeds" aria-label={props.t("speedGroup")}>
      <For each={SPEEDS}>
        {(value) => (
          <button
            type="button"
            aria-pressed={props.speed() === value ? "true" : "false"}
            onClick={() => {
              props.onSpeed(value);
            }}
          >
            {value}×
          </button>
        )}
      </For>
    </fieldset>
    <button type="button" onClick={props.onReset}>
      {props.t("reset")}
    </button>
    <button
      type="button"
      aria-label={props.locale() === "zh" ? props.t("switchToEnglish") : props.t("switchToChinese")}
      onClick={props.onToggleLocale}
    >
      {props.locale() === "zh" ? props.t("languageEnglish") : props.t("languageChinese")}
    </button>
    <button type="button" class="help" aria-label={props.t("help")} onClick={props.onHelp}>
      ?
    </button>
  </footer>
);
