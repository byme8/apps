import type { Scenario } from "../../script/step";
import { behind } from "./behind";
import { compacting } from "./compacting";
import { files } from "./files";
import { limits } from "./limits";
import { silent } from "./silent";

export const lookingAround: Scenario[] = [silent, compacting, files, limits, ...behind];
