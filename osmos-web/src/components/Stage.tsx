type Props = {
  refs: { canvas?: HTMLCanvasElement; host?: HTMLDivElement };
  label: string;
  onPointerDown: (event: PointerEvent) => void;
};

export const Stage = (props: Props) => (
  <div
    id="stage"
    ref={(element) => {
      props.refs.host = element;
    }}
  >
    <canvas
      ref={(element) => {
        props.refs.canvas = element;
      }}
      aria-label={props.label}
      onPointerDown={props.onPointerDown}
    />
  </div>
);
