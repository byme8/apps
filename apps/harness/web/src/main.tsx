import "./styles.css";

import { followPlace } from "@nobs/ui-kit-web/place";
import { keepFocusOnPress } from "@nobs/ui-kit-web/pressing";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App";
import { followBoard } from "./board/follow";
import { followTyped } from "./composer/typed";
import { follow } from "./link/store";
import { guardFocus } from "./page/focus";
import { follow as followKeys } from "./shell/keys";
import { followOver } from "./shell/over";
import { followSidebar } from "./sidebar/follow";

const root = document.getElementById("root");

if (root) {
  guardFocus();
  followPlace();
  keepFocusOnPress();
  followKeys();
  followTyped();
  followSidebar();
  followOver();
  followBoard();
  follow();

  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
