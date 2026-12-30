import { Checkbox } from "@nobs/ui-kit-web/checkbox";

import type { Filled, Finish, KindForm } from "../../link/types";
import { SMALL } from "../../settings/layout";
import { fill } from "../acts";
import { Field } from "./Field";
import { type Segment, Segments } from "./Segments";

const FINISHES: Segment<Finish>[] = [
  ["completed", "Done", "The tool ends well"],
  ["failed", "Failed", "The tool ends with an error"],
  ["later", "Later", "The tool goes on until you finish it under Running"],
];

function Ending({ filled, kind }: { filled: Filled; kind: KindForm }) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-x-3 gap-y-2">
      {kind.asks !== null && (
        <label className="flex cursor-pointer items-center gap-2 text-sm">
          <Checkbox checked={filled.asks} onCheckedChange={(asks) => fill({ asks })} />
          Ask for permission first
        </label>
      )}
      {kind.hasFinish && (
        <div className="flex items-center gap-2">
          <span className={SMALL}>Finish</span>
          <Segments
            label="Finish"
            onPick={(finish) => fill({ finish })}
            segments={FINISHES}
            value={filled.finish}
          />
        </div>
      )}
    </div>
  );
}

export function ToolForm({ filled, kind }: { filled: Filled; kind: KindForm }) {
  return (
    <>
      {kind.fields.map(({ label, isLong }, at) => (
        <Field
          isLong={isLong}
          key={label}
          label={label}
          onText={(text) => fill({ texts: filled.texts.with(at, text) })}
          text={filled.texts[at] ?? ""}
        />
      ))}
      {(kind.asks !== null || kind.hasFinish) && <Ending filled={filled} kind={kind} />}
    </>
  );
}
