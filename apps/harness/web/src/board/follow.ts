import { followCurrent } from "./current";
import { followEscape } from "./escape";
import { followNewTask } from "./newTask/opening";

export function followBoard(): void {
  followCurrent();
  followEscape();
  followNewTask();
}
