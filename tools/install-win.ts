import type { AppConfig } from "./app-config";

export async function installWindows(config: AppConfig): Promise<number> {
  console.error(`install is not implemented on Windows yet (${config.root})`);
  return 1;
}
