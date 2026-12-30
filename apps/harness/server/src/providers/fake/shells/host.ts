export const HOST = `
const { spawn } = require("node:child_process");
const { createInterface } = require("node:readline");
const running = new Map();

function end(child) {
  try {
    process.kill(-child.pid, "SIGTERM");
  } catch {}
}

const asked = createInterface({ input: process.stdin });

asked.on("line", (line) => {
  const { id, command, stop } = JSON.parse(line);

  if (stop) {
    const child = running.get(id);

    if (child) {
      end(child);
    }

    return;
  }

  const child = spawn("/bin/sh", ["-c", command], { stdio: "ignore", detached: true });

  running.set(id, child);

  child.on("exit", (code) => {
    running.delete(id);
    process.stdout.write(JSON.stringify({ id, code }) + "\\n");
  });
});

asked.on("close", () => {
  running.forEach(end);
  process.exit(0);
});
`;
