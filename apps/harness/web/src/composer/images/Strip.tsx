import { useEffect } from "react";

import { beforeIntent } from "../../link/store";
import type { MessageBox } from "../../link/types";
import { forgetWhenSent, useFailure } from "./add";
import { Adding, Tile } from "./Tile";

const TILES = "flex max-h-[min(208px,25vh)] flex-wrap gap-2 overflow-y-auto";

export function Strip({ messageBox }: { messageBox: MessageBox }) {
  const { images, isAdding, problem, refusal } = messageBox;
  const failure = useFailure();
  const said = refusal ?? failure ?? problem;
  const hasTiles = images.length > 0 || isAdding;

  useEffect(() => beforeIntent(forgetWhenSent), []);

  if (!hasTiles && said === null) {
    return null;
  }

  return (
    <div className="-mb-1 flex flex-col gap-1.5 px-4 pt-4">
      {hasTiles && (
        <div aria-label="Images" className={TILES} role="group">
          {images.map((image, at) => (
            <Tile image={image} key={image.name} number={at + 1} />
          ))}
          {isAdding && <Adding />}
        </div>
      )}
      {said !== null && (
        <p className="readable text-destructive-foreground text-small" role="alert">
          {said}
        </p>
      )}
    </div>
  );
}
