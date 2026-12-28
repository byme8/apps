import { tell } from "./tell";

const XLINK = "http://www.w3.org/1999/xlink";
const LINKS = "a, area";
const OPENS = ["http:", "https:", "mailto:"];
const MIDDLE = 1;

function addressOf(event: MouseEvent): string | null {
  const link = event.composedPath().find((part): part is Element => {
    return part instanceof Element && part.matches(LINKS);
  });

  return link?.getAttribute("href") ?? link?.getAttributeNS(XLINK, "href") ?? null;
}

function resolved(address: string): URL | undefined {
  try {
    return new URL(address, document.baseURI);
  } catch {
    return undefined;
  }
}

function isBeside({ protocol, host }: URL): boolean {
  return protocol === location.protocol && host === location.host;
}

function follow(event: MouseEvent): void {
  const address = addressOf(event);

  if (address === null || address.startsWith("#")) {
    return;
  }

  event.preventDefault();

  const url = resolved(address);

  if (url && OPENS.includes(url.protocol) && !isBeside(url)) {
    tell({ kind: "link", url: url.href });
  }
}

export function followLinks(): void {
  window.addEventListener("click", follow, true);

  window.addEventListener(
    "auxclick",
    (event) => {
      if (event.button === MIDDLE) {
        follow(event);
      }
    },
    true,
  );
}
