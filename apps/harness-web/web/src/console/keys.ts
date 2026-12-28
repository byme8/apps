import { intendFurther } from "../link/further";
import { closes } from "../settings/keys";

export function followKeys(): void {
  document.addEventListener("contextmenu", (event) => event.preventDefault());

  document.addEventListener(
    "keydown",
    (event) => {
      if (event.key !== "Escape" && closes(event)) {
        event.preventDefault();
        intendFurther({ kind: "closeWindow" });
      }
    },
    true,
  );
}
