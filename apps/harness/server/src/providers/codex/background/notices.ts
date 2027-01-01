const NOTICE = /<worker_runs>\n([^]*?)\n<\/worker_runs>\n*/;

export function withoutRuns(context: string, runs: string[]): string {
  return context.replace(NOTICE, (notice, lines: string) => {
    const all = lines.split("\n");
    const left = all.filter((line) => !runs.some((run) => line.includes(`(${run})`)));

    if (left.length === 0) {
      return "";
    }

    return notice.replace(lines, () => left.join("\n"));
  });
}
