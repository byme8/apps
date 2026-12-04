import type { Scene } from "../../Core/tools/snapshot";

const window = (name: string): Scene => ({ name, args: ["--window", name], env: () => ({}) });

export const scenes: Scene[] = [window("settings"), window("hud"), window("recovery")];
