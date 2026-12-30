import { Checkbox } from "@nobs/ui-kit-web/checkbox";
import { Field } from "@nobs/ui-kit-web/field";
import { Input } from "@nobs/ui-kit-web/input";
import { NumberField } from "@nobs/ui-kit-web/number-field";
import { CheckboxMark, OptionRadio } from "@nobs/ui-kit-web/option-mark";
import { Radio, RadioGroup } from "@nobs/ui-kit-web/radio-group";
import { Select, SelectItem, SelectPopup, SelectTrigger } from "@nobs/ui-kit-web/select";
import { Textarea } from "@nobs/ui-kit-web/textarea";
import { useState } from "react";

import { Line, Shown } from "../Shown";

const ROLES = ["Member", "Admin"];
const WRONG = "Enter an address with an @.";

function Role({ error = null }: { error?: string | null }) {
  const [role, setRole] = useState<string | null>("Member");

  return (
    <Field error={error} hint="An admin can add members." label="Role">
      {(control) => (
        <Select onValueChange={setRole} value={role}>
          <SelectTrigger {...control}>{role}</SelectTrigger>
          <SelectPopup label="Role">
            {ROLES.map((name) => (
              <SelectItem key={name} value={name}>
                {name}
              </SelectItem>
            ))}
          </SelectPopup>
        </Select>
      )}
    </Field>
  );
}

function Plain() {
  return (
    <div className="flex w-80 flex-col gap-5">
      <Field hint="The invitation goes here." label="Email">
        {(control) => <Input {...control} placeholder="name@example.com" type="email" />}
      </Field>
      <Role />
      <Field hint="Shown above, before you type." isHintFirst label="Note">
        {(control) => <Textarea {...control} />}
      </Field>
      <Field hint="They get a link by mail." isInline label="Send an invitation">
        {(control) => <Checkbox {...control} defaultChecked />}
      </Field>
    </div>
  );
}

function Wrong() {
  return (
    <div className="flex w-80 flex-col gap-5">
      <Field error={WRONG} label="Email">
        {(control) => <Input {...control} defaultValue="ana.example.com" />}
      </Field>
      <Role error="Choose a role you may give." />
      <Field error="Write a note." label="Note">
        {(control) => <Textarea {...control} />}
      </Field>
      <Field label="Not available">
        {(control) => <Input {...control} defaultValue="Fixed" disabled />}
      </Field>
    </div>
  );
}

function Choices() {
  return (
    <Line>
      <RadioGroup aria-label="Scope" defaultValue="one">
        {[
          ["one", "This version"],
          ["all", "Every version"],
        ].map(([value, name]) => (
          <label className="flex cursor-pointer items-center gap-2 text-sm" key={value}>
            <Radio value={value} />
            {name}
          </label>
        ))}
      </RadioGroup>
      <NumberField defaultValue={3} label="Copies" min={0} />
      <NumberField defaultValue={1204} digits={4} label="Entries" />
      <OptionRadio checked />
      <OptionRadio checked={false} />
      <CheckboxMark checked />
      <CheckboxMark checked={false} />
    </Line>
  );
}

export function Fields() {
  return (
    <>
      <Shown from="field" title="Fields with hints, and with errors">
        <div className="flex flex-wrap gap-12">
          <Plain />
          <Wrong />
        </div>
      </Shown>
      <Shown from="radio-group" title="Radio group, number field and marks">
        <Choices />
      </Shown>
    </>
  );
}
