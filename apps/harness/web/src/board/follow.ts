import { followCurrent } from "./current";
import { followEscape } from "./escape";

export function followBoard(): void {
  followCurrent();
  followEscape();
}
