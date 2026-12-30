import { intend } from "../link/store";

export function paste(): void {
  intend({ kind: "paste" });
}
