import { Toggle } from "@nobs/ui-kit-web/toggle";
import { ToggleGroup } from "@nobs/ui-kit-web/toggle-group";

import { Reason } from "../Reason";

export type Segment<Value extends string> = [value: Value, name: string, about?: string];

type SegmentsProps<Value extends string> = {
  label: string;
  onPick: (value: Value) => void;
  segments: Segment<Value>[];
  value: Value;
};

export function Segments<Value extends string>(props: SegmentsProps<Value>) {
  const { label, onPick, segments, value } = props;

  return (
    <ToggleGroup<Value>
      aria-label={label}
      onValueChange={([picked]) => picked !== undefined && onPick(picked)}
      value={[value]}
    >
      {segments.map(([one, name, about]) => (
        <Reason about={about} key={one}>
          <Toggle<Value> aria-description={about} value={one}>
            {name}
          </Toggle>
        </Reason>
      ))}
    </ToggleGroup>
  );
}
