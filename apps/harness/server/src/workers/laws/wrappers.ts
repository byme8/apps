const listed = (words: string) => words.split(" ").filter(Boolean);

export const WRAPPERS = new Map(
  [
    ["sudo", "-u -g -h -p -C -r -t -T -U -D -R --user --group"],
    ["doas", "-u -C"],
    ["env", "-u -C -P --unset --chdir"],
    ["xargs", "-n -P -I -L -s -d -E -J -R -S -a --max-args --max-procs --delimiter --arg-file"],
    ["parallel", "-j -n -N -I --jobs --max-args"],
    ["nice", "-n --adjustment"],
    ["ionice", "-c -n --class --classdata"],
    ["stdbuf", "-i -o -e --input --output --error"],
    ["setsid", ""],
    ["caffeinate", "-t -w"],
    ["exec", "-a"],
  ].map(([name, valued]) => [name!, listed(valued!)] as const),
);

const OF_UV =
  "--with --with-requirements --python -p --package --directory --project --extra --group " +
  "--env-file --index --index-url --from --config-file --cache-dir";

const OF_NODE = "-p --package -w --workspace --prefix --filter -F -C --dir --cwd";
const OF_CONDA = "-n --name -p --prefix --cwd";
const OF_PYTHON = "-C -P --directory --project -p --python -e --env";

export const RUNNERS = new Map(
  [
    ["npx pnpx bunx", "", OF_NODE],
    ["uvx", "", OF_UV],
    ["uv", "run", OF_UV],
    ["poetry pdm pipenv rye hatch", "run", OF_PYTHON],
    ["conda mamba micromamba", "run", OF_CONDA],
    ["npm", "exec x", OF_NODE],
    ["pnpm yarn", "exec dlx", OF_NODE],
    ["bun", "x", "--cwd"],
    ["bundle", "exec", "--gemfile"],
  ].flatMap(([names, subs, valued]) =>
    listed(names!).map((name) => [name, { subs: listed(subs!), valued: listed(valued!) }] as const),
  ),
);
