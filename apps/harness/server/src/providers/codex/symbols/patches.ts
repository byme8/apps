const HEADERS = ["*** Add File: ", "*** Delete File: ", "*** Update File: ", "*** Move to: "];
const AROUND = /^\p{White_Space}+|\p{White_Space}+$/gu;

export function patchedPaths(patch: string): string[] {
  const paths = patch.split("\n").flatMap((line) => {
    const trimmed = line.replace(AROUND, "");
    const header = HEADERS.find((start) => trimmed.startsWith(start));

    return header === undefined ? [] : [trimmed.slice(header.length)];
  });

  return [...new Set(paths)];
}
