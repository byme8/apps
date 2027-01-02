import type { MouseEvent } from "react";

export function once(run: () => void): (event: MouseEvent) => void {
  return ({ detail }) => {
    if (detail < 2) {
      run();
    }
  };
}
