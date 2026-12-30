const NAME = "min-w-0 max-w-full shrink-0 truncate font-medium text-foreground";
const FOLDERS = "min-w-0 truncate text-left text-muted-foreground";

function joined(folders: string[]): string {
  const [top = "", ...rest] = folders;

  return [
    top,
    ...rest.flatMap((name, at) => (top === "/" && at === 0 ? [name] : ["/", name])),
  ].join(" ");
}

export function PathBar({ path, parts }: { path: string; parts: string[] }) {
  const folders = parts.slice(0, -1);
  const isAtTop = folders.length === 1 && folders[0] === "/";

  return (
    <h2 aria-label={path} className="readable flex min-w-0 flex-1 gap-1.5 px-1" data-tip={path}>
      {folders.length > 0 && (
        <span className={FOLDERS} dir="rtl">
          <bdi>{isAtTop ? "/" : `${joined(folders)} /`}</bdi>
        </span>
      )}
      <span className={NAME}>{parts.at(-1)}</span>
    </h2>
  );
}
