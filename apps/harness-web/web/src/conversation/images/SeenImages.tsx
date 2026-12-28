import { useShallow } from "zustand/react/shallow";

import { useSeen } from "../../link/store";
import type { KeptImage, Row, Run } from "../../link/types";
import { Picture } from "./Picture";

function imagesOf(row: Row | undefined): KeptImage[] {
  return row?.kind === "tool" ? (row.images ?? []) : [];
}

export function SeenImages({ images }: { images: KeptImage[] }) {
  if (images.length === 0) {
    return null;
  }

  return (
    <div className="flex flex-wrap items-start gap-2 ps-8 pt-1 pb-2">
      {images.map(({ name, address }, at) => (
        <Picture
          address={address}
          className="h-40 rounded-[var(--radius-button)] border border-border object-scale-down"
          key={name}
          name={`Image ${at + 1}`}
        />
      ))}
    </div>
  );
}

export function SeenInRun({ run: { first, last } }: { run: Run }) {
  const images = useSeen(
    useShallow(({ order, rows }) => {
      const inside = order.slice(order.indexOf(first), order.indexOf(last) + 1);

      return inside.flatMap((entry) => imagesOf(rows.get(entry)));
    }),
  );

  return <SeenImages images={images} />;
}
