import { cn } from "@nobs/ui-kit-web/cn";
import type { ReactNode } from "react";

import type { ConsoleState, OpenAsk, RunningTool } from "../link/types";
import { SettingsSection, SMALL } from "../settings/layout";
import { finish, takeBack } from "./acts";
import { Field, FormActions } from "./forms/Field";
import { keepHere, useHere } from "./keep";
import { Press, type Why } from "./Reason";

function Entry({ children, title }: { children: ReactNode; title: string }) {
  return (
    <div aria-label={title} className="space-y-2.5 px-4 py-3" role="group">
      <h3 className="readable wrap-anywhere font-medium text-sm">{title}</h3>
      {children}
    </div>
  );
}

function Asked({ request: { id, title, asked }, why }: { request: OpenAsk; why: Why }) {
  return (
    <Entry title={title}>
      <p className={cn(SMALL, "readable")}>{`Harness was asked: ${asked}`}</p>
      <FormActions>
        <Press onPress={() => takeBack(id)} why={why}>
          Take back
        </Press>
      </FormActions>
    </Entry>
  );
}

function Tool({ tool, why }: { tool: RunningTool; why: Why }) {
  const { id, title, output } = tool;
  const written = useHere((kept) => kept.outputs[id]);

  return (
    <Entry title={title}>
      <Field
        isLong
        label="Output"
        onText={(text) => keepHere(({ outputs }) => ({ outputs: { ...outputs, [id]: text } }))}
        text={written ?? output}
      />
      <FormActions>
        <Press onPress={() => finish(tool, true)} why={why}>
          Failed
        </Press>
        <Press onPress={() => finish(tool, false)} variant="default" why={why}>
          Done
        </Press>
      </FormActions>
    </Entry>
  );
}

export function Running({ state: { requests, tools, why } }: { state: ConsoleState }) {
  return (
    <SettingsSection title="Running">
      {requests.map((request) => (
        <Asked key={request.id} request={request} why={why.takeBack} />
      ))}
      {tools.map((tool) => (
        <Tool key={tool.id} tool={tool} why={why.act} />
      ))}
    </SettingsSection>
  );
}
