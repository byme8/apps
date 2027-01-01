import { followKeys } from "./keys";
import { followLinks } from "./links";
import { giveOffer } from "./offer";
import { followPlace, goTo } from "./place";
import { followSideways } from "./sideways";
import { followSize } from "./size";
import { host, type Place, tell } from "./tell";
import { followZoom, slideBy } from "./zoom";

type Theme = {
  appearance: "light" | "dark";
  variables: Record<string, string>;
  large?: boolean;
};

const root = document.documentElement;
const MOST_HOSTS = 5;
const blocked = new Set<string>();

function wear({ appearance, variables }: Theme): void {
  root.style.setProperty("color-scheme", appearance);

  for (const [name, value] of Object.entries(variables)) {
    root.style.setProperty(name, value);
  }

  window.dispatchEvent(new Event("harness-theme"));
}

function firstTheme(): Theme | undefined {
  try {
    return JSON.parse(decodeURIComponent(location.hash.slice(1))) as Theme;
  } catch {
    return undefined;
  }
}

window.addEventListener(
  "message",
  (event) => {
    if (event.source !== host) {
      event.stopImmediatePropagation();

      return;
    }

    const { harness } = (event.data ?? {}) as { harness?: Theme | { place: Place } | { slide: number } };

    if (harness) {
      event.stopImmediatePropagation();

      if ("place" in harness) {
        goTo(harness.place);
      } else if ("slide" in harness) {
        slideBy(harness.slide);
      } else {
        wear(harness);
      }
    }
  },
  true,
);

document.addEventListener("securitypolicyviolation", ({ blockedURI }) => {
  const known = blocked.size;

  try {
    const { host: name } = new URL(blockedURI);

    if (name && blocked.size < MOST_HOSTS) {
      blocked.add(name);
    }
  } catch {
    return;
  }

  if (blocked.size > known) {
    tell({ kind: "blocked", hosts: [...blocked] });
  }
});

window.addEventListener("contextmenu", (event) => event.preventDefault(), true);

for (const name of ["RTCPeerConnection", "webkitRTCPeerConnection", "RTCDataChannel"]) {
  Reflect.deleteProperty(window, name);
}

const first = firstTheme();

if (first) {
  wear(first);
}

giveOffer();
followLinks();
followKeys();

if (first?.large) {
  root.dataset.large = "";
  followPlace();
  followZoom();
  followSideways();
} else {
  followSize();
}
