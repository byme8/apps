import { intendHere, useSeen } from "../link/store";
import { showRequest } from "../requests/view";
import { closeOver } from "../shell/over";
import { focusMessage } from "../shell/places";

export function showSubAgent(id: string): void {
  closeOver();

  if (useSeen.getState().scope?.subAgent === id) {
    focusMessage();
  } else {
    intendHere((thread) => ({ kind: "show", scope: { thread, subAgent: id } }));
  }
}

export function backToThread(request: number | null = null): void {
  const { scope } = useSeen.getState();

  if (!scope) {
    return;
  }

  const forget = useSeen.subscribe((now) => {
    const isSame = now.scope?.thread === scope.thread;

    if (isSame && now.scope?.subAgent === scope.subAgent) {
      return;
    }

    forget();

    if (isSame && now.scope?.subAgent === null) {
      setTimeout(() => {
        if (request !== null) {
          showRequest(request);
        }

        focusMessage();
      });
    }
  });

  intendHere((thread) => ({ kind: "show", scope: { thread, subAgent: null } }));
}
