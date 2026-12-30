import "../styles.css";

import { keepFocusOnPress } from "@nobs/ui-kit-web/pressing";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { followFurther } from "../link/further";
import { Console } from "./Console";
import { followAnswers } from "./keep";
import { followKeys } from "./keys";
import { followFocus } from "./places";

const root = document.getElementById("root");

if (root) {
  followKeys();
  followFocus();
  keepFocusOnPress();
  followAnswers();
  followFurther();

  createRoot(root).render(
    <StrictMode>
      <Console />
    </StrictMode>,
  );
}
