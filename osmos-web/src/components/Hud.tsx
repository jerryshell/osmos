import type { Accessor } from "solid-js";
import type { Stats } from "../ecology";
import type { MessageKey } from "../i18n";

type Props = {
  stats: Accessor<Stats>;
  seed: Accessor<number>;
  t: (key: MessageKey) => string;
  format: (value: number, digits?: number) => string;
};

const Stat = (props: { label: string; value: string }) => (
  <div>
    <dt>{props.label}</dt>
    <dd>{props.value}</dd>
  </div>
);

export const Hud = (props: Props) => (
  <header id="hud">
    <div class="brand">
      <span class="brand-name">{props.t("brand")}</span>
      <span class="brand-tag">{props.t("tagline")}</span>
    </div>
    <dl class="stats">
      <Stat label={props.t("population")} value={props.format(props.stats().population)} />
      <Stat label={props.t("births")} value={props.format(props.stats().births)} />
      <Stat label={props.t("deaths")} value={props.format(props.stats().deaths)} />
      <Stat label={props.t("tick")} value={props.format(props.stats().tick)} />
      <Stat label={props.t("meanEnergy")} value={props.format(props.stats().meanEnergy, 2)} />
      <Stat label={props.t("bonds")} value={props.format(props.stats().bonds)} />
      <Stat label={props.t("kills")} value={props.format(props.stats().kills)} />
      <Stat label={props.t("seed")} value={props.format(props.seed())} />
    </dl>
  </header>
);
