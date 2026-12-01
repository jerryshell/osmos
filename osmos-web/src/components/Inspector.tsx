import type { Accessor } from "solid-js";
import type { Detail } from "../ecology";
import type { MessageKey } from "../i18n";

type Props = {
  detail: Accessor<Detail>;
  t: (key: MessageKey) => string;
  format: (value: number, digits?: number) => string;
  onClose: () => void;
};

const Field = (props: { label: string; value: string }) => (
  <div>
    <dt>{props.label}</dt>
    <dd>{props.value}</dd>
  </div>
);

export const Inspector = (props: Props) => (
  <aside id="inspector" aria-label={props.t("inspector")}>
    <header>
      <span>
        {props.t("inspector")} #{props.format(props.detail().id)}
      </span>
      <button
        type="button"
        class="icon"
        aria-label={props.t("close")}
        onClick={props.onClose}
      >
        ×
      </button>
    </header>
    <dl>
      <Field label={props.t("cellEnergy")} value={props.format(props.detail().energy, 2)} />
      <Field label={props.t("cellAge")} value={props.format(props.detail().age)} />
      <Field label={props.t("cellHue")} value={`${props.format(props.detail().hue * 360)}°`} />
      <Field
        label={props.t("cellMetabolism")}
        value={props.format(props.detail().metabolism, 2)}
      />
      <Field
        label={props.t("cellMutation")}
        value={props.format(props.detail().mutation, 3)}
      />
      <Field label={props.t("cellSplit")} value={props.format(props.detail().split, 2)} />
      <Field
        label={props.t("cellThrust")}
        value={props.format(props.detail().thrust, 2)}
      />
      <Field label={props.t("cellIntake")} value={props.format(props.detail().gate, 2)} />
    </dl>
  </aside>
);
