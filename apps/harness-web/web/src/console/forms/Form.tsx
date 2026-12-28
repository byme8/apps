import type { KindForm } from "../../link/types";
import { closeForm, sendForm } from "../acts";
import type { OpenForm } from "../keep";
import { Press, type Why } from "../Reason";
import { FormActions, FormFrame, FormProblem } from "./Field";
import { PlanForm } from "./PlanForm";
import { QuestionForm } from "./QuestionForm";
import { goOf } from "./starts";
import { ToolForm } from "./ToolForm";

type FormProps = { form: OpenForm; kind: KindForm; why: Why };

export function Form({ form: { filled, problem }, kind, why }: FormProps) {
  return (
    <FormFrame onClose={closeForm} title={kind.label}>
      {filled.kind === "question" && <QuestionForm questions={filled.questions} />}
      {filled.kind === "plan" && <PlanForm steps={filled.steps} />}
      <ToolForm filled={filled} kind={kind} />
      <FormProblem problem={problem} />
      <FormActions>
        <Press onPress={closeForm}>Close</Press>
        <Press onPress={sendForm} variant="default" why={why}>
          {goOf(filled)}
        </Press>
      </FormActions>
    </FormFrame>
  );
}
