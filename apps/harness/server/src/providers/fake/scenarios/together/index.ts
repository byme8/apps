import type { Scenario } from "../../script/step";
import { notesMeanwhile } from "./notes";
import { trees } from "./trees";
import { waitingForThreads } from "./waiting";

export const workingTogether: Scenario[] = [...trees, notesMeanwhile, ...waitingForThreads];
