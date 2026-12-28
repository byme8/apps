import "./styles.css";

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App";
import { followTyped } from "./composer/typed";
import { follow } from "./link/store";
import { guardFocus } from "./page/focus";
import { follow as followKeys } from "./shell/keys";
import { followOver } from "./shell/over";
import { followSidebar } from "./sidebar/follow";
import { followPlace } from "./ui/place";
import { keepFocusOnPress } from "./ui/pressing";

const root = document.getElementById("root");

if (root) {
  guardFocus();
  followPlace();
  keepFocusOnPress();
  followKeys();
  followTyped();
  followSidebar();
  followOver();
  follow();

  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
