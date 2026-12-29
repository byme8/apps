import type { Scenario } from "../../script/step";
import { compacting } from "./compacting";
import { silent } from "./silent";

export const lookingAround: Scenario[] = [silent, compacting];
