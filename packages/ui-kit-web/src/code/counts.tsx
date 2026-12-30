type CountsProps = { counts: { added: number; removed: number } };

export function Counts({ counts: { added, removed } }: CountsProps) {
  return (
    <span
      aria-label={`${added} added, ${removed} removed`}
      className="inline-flex shrink-0 items-center gap-1.5 text-small tabular-nums"
      role="group"
    >
      <span className="text-success">+{added}</span>
      <span className="text-destructive-foreground">-{removed}</span>
    </span>
  );
}
