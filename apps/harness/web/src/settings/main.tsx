import "../styles.css";

import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { followFurther } from "../link/further";
import { keepFocusOnPress } from "../ui/pressing";
import { followKeys } from "./keys";
import { Settings } from "./Settings";

const root = document.getElementById("root");

if (root) {
  followKeys();
  followFurther();
  keepFocusOnPress();

  createRoot(root).render(
    <StrictMode>
      <Settings />
    </StrictMode>,
  );
}
