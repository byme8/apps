import { useEffect } from "react";

import { useSeen } from "../link/store";
import { Chip } from "./Chip";
import { CommentField } from "./CommentField";
import { followCiting } from "./selection";

function InThread() {
  useEffect(followCiting, []);

  return (
    <>
      <Chip />
      <CommentField />
    </>
  );
}

export function Citing() {
  const thread = useSeen(({ scope }) => (scope?.subAgent === null ? scope.thread : null));

  return thread !== null && <InThread key={thread} />;
}
