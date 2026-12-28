import type { Page } from "../../../../web/node_modules/@playwright/test";

type Holding = Window & { letDataIn?: () => void };

export function holdData(): void {
  const Plain = window.WebSocket;
  const held: (() => void)[] = [];
  let isHeld = true;

  (window as Holding).letDataIn = () => {
    isHeld = false;
    held.splice(0).forEach((hear) => hear());
  };

  window.WebSocket = class extends Plain {
    override addEventListener(kind: string, heard: (event: Event) => void): void {
      super.addEventListener(kind, (event: Event) => {
        if (isHeld && kind === "message") {
          held.push(() => heard(event));
        } else {
          heard(event);
        }
      });
    }
  } as typeof WebSocket;
}

export function letDataIn(page: Page): Promise<void> {
  return page.evaluate(() => (window as Holding).letDataIn?.());
}
