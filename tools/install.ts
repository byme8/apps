import type { AppConfig } from "./app-config";
import { installMac } from "./install-mac";
import { installWindows } from "./install-win";

export async function install(config: AppConfig): Promise<number> {
  switch (process.platform) {
    case "darwin":
      return installMac(config);
    case "win32":
      return installWindows(config);
    default:
      console.error(`install is not supported on ${process.platform}`);
      return 1;
  }
}
