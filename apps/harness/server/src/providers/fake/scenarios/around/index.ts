import type { Scenario } from "../../script/step";
import { compacting } from "./compacting";
import { limits } from "./limits";
import { silent } from "./silent";

export const lookingAround: Scenario[] = [silent, compacting, limits];
