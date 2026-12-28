import { closeSave, fillSave, sendSave } from "../acts";
import { Field, FormActions, FormFrame, FormProblem } from "./Field";
import type { SaveForm as Open } from "../keep";
import { Press, type Why } from "../Reason";

export function SaveForm({ save: { name, about, problem }, why }: { save: Open; why: Why }) {
  return (
    <FormFrame onClose={closeSave} title="Save as scenario">
      <Field
        label="Name"
        onEnter={sendSave}
        onText={(now) => fillSave({ name: now })}
        text={name}
      />
      <FormProblem problem={problem} />
      <Field
        label="Description"
        onEnter={sendSave}
        onText={(now) => fillSave({ about: now })}
        text={about}
      />
      <FormActions>
        <Press onPress={closeSave}>Cancel</Press>
        <Press onPress={sendSave} variant="default" why={why}>
          Save scenario
        </Press>
      </FormActions>
    </FormFrame>
  );
}
