import { expect, test, vi } from "vitest";

import { countOf } from "../../src/composer/queue/words";
import { canBeSent } from "../../src/composer/sendable";
import { NO_PARTS } from "../../src/link/applyParts";
import { QUEUE } from "../fixtures/message-box";

vi.mock("../../src/link/carrier", () => ({ carrier: {} }));

const { messageBox } = NO_PARTS;

test("a message can be sent when the core takes it and it is not blank", () => {
  const ready = { ...messageBox, canSend: true };

  expect(canBeSent(ready, false)).toBe(true);
  expect(canBeSent(ready, true)).toBe(false);
  expect(canBeSent(messageBox, false)).toBe(false);
  expect(canBeSent({ ...ready, refusal: "It does not take images." }, false)).toBe(false);
});

test("the queue says how many wait and whether they are held", () => {
  expect(countOf(QUEUE)).toBe("3 waiting");
  expect(countOf({ ...QUEUE, isHeld: true })).toBe("3 waiting, held");
});
