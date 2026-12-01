import {
  Dialog,
  DialogBackdrop,
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@ui-sdk/solid/dialog";
import type { MessageKey } from "../i18n";

type Props = {
  t: (key: MessageKey) => string;
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

export const HelpDialog = (props: Props) => (
  <Dialog open={props.open} onOpenChange={props.onOpenChange}>
    <DialogBackdrop />
    <DialogContent aria-label={props.t("helpTitle")}>
      <header class="dialog-head">
        <DialogTitle>{props.t("helpTitle")}</DialogTitle>
        <DialogClose class="icon" aria-label={props.t("close")}>
          ×
        </DialogClose>
      </header>
      <DialogDescription>{props.t("helpIntro")}</DialogDescription>
      <h3>{props.t("helpLegend")}</h3>
      <ul class="legend">
        <li>
          <span class="dot food" aria-hidden="true" />
          {props.t("legendFood")}
        </li>
        <li>
          <span class="dot feed" aria-hidden="true" />
          {props.t("legendFeed")}
        </li>
        <li>
          <span class="dot bond" aria-hidden="true" />
          {props.t("legendBond")}
        </li>
        <li>
          <span class="dot kill" aria-hidden="true" />
          {props.t("legendKill")}
        </li>
        <li>
          <span class="dot cell" aria-hidden="true" />
          {props.t("legendCell")}
        </li>
      </ul>
      <h3>{props.t("helpControls")}</h3>
      <ul class="keys">
        <li>{props.t("helpSpace")}</li>
        <li>{props.t("helpClick")}</li>
        <li>{props.t("helpReset")}</li>
      </ul>
    </DialogContent>
  </Dialog>
);
