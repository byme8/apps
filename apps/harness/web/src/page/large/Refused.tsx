import { OpenOutside } from "./OpenOutside";

type RefusedProps = { number: number; text: string; url: string | null };

export function Refused({ number, text, url }: RefusedProps) {
  return (
    <div className="flex flex-1 flex-col items-center justify-center gap-3 px-6 text-center">
      <p className="readable wrap-anywhere text-muted-foreground" role="alert">
        {text}
      </p>
      {url !== null && <OpenOutside number={number} variant="outline" />}
    </div>
  );
}
