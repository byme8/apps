import { useShade } from "../appearance";

const RIGHTS = "allow-scripts allow-forms allow-same-origin";

export function Site({ address, title }: { address: string; title: string }) {
  const colorScheme = useShade();

  return (
    <iframe
      className="absolute inset-0 size-full border-0"
      sandbox={RIGHTS}
      src={address}
      style={{ backgroundColor: "Canvas", colorScheme }}
      title={title}
    />
  );
}
