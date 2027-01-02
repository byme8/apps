import { ask, emulatorName } from "./job";

export type Target = { kind: "phone" | "emulator"; name: string; isProtected: boolean };

const PICKED = /^android target: (phone|emulator) "([^"]+)"/;

export async function chooseTarget(onEmulator: boolean): Promise<Target> {
  if (onEmulator) {
    return { kind: "emulator", name: await emulatorName(), isProtected: false };
  }

  const answer = await ask("pick", "android");
  const picked = PICKED.exec(answer);

  console.log(answer);

  if (!picked) {
    throw new Error("device.ts named no Android device");
  }

  const kind = picked[1] as Target["kind"];

  return { kind, name: picked[2] ?? "", isProtected: answer.includes("(protected") };
}
