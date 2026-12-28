import type { KeptImage } from "../../link/types";
import { Picture } from "./Picture";

export function SentImages({ images }: { images: KeptImage[] }) {
  return (
    <div className="flex max-w-[85%] flex-wrap items-start justify-end gap-2">
      {images.map(({ name, address }, at) => (
        <Picture
          address={address}
          className="max-h-40 object-contain"
          key={name}
          name={`Image ${at + 1}`}
        />
      ))}
    </div>
  );
}
