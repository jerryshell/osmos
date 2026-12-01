import type { MessageKey } from "../i18n";

type Props = {
  t: (key: MessageKey) => string;
  onRetry: () => void;
};

export const ErrorCard = (props: Props) => (
  <div id="error" role="alert">
    <h1>{props.t("errorTitle")}</h1>
    <p>{props.t("errorMessage")}</p>
    <button type="button" onClick={props.onRetry}>
      {props.t("retry")}
    </button>
  </div>
);
