import { Button } from "@nobs/ui-kit-web/button";
import { Notice } from "@nobs/ui-kit-web/notice";
import { Progress } from "@nobs/ui-kit-web/progress";
import { EmptyState, ErrorState, LoadingState } from "@nobs/ui-kit-web/state";
import { TextLink } from "@nobs/ui-kit-web/text-link";

import { Shown } from "../Shown";

const PART = "rounded-xl border border-border/60";

function Notices() {
  return (
    <div className="flex max-w-3xl flex-col gap-3">
      <Notice action={<TextLink href="#/messages">Show them</TextLink>}>
        Two sessions are archived.
      </Notice>
      <Notice>This agent is archived. Its sessions stay readable.</Notice>
      <Notice kind="success">The member was added.</Notice>
      <Notice action={<Button>Try again</Button>} kind="warning" title="This may be out of date">
        The sessions could not be refreshed.
      </Notice>
      <Notice kind="error" title="The context was not saved">
        Someone else saved version 15 while you were editing.
      </Notice>
    </div>
  );
}

function States() {
  return (
    <div className="grid grid-cols-3 gap-4">
      <div className={PART}>
        <EmptyState action={<Button variant="default">Add agent</Button>} title="No agents yet">
          An agent appears here after its first session.
        </EmptyState>
      </div>
      <div className={PART}>
        <LoadingState label="Loading sessions" />
      </div>
      <div className={PART}>
        <ErrorState action={<Button>Try again</Button>} title="Could not load the sessions">
          The server did not answer.
        </ErrorState>
      </div>
    </div>
  );
}

export function Messages() {
  return (
    <>
      <Shown from="notice" title="Notices">
        <Notices />
      </Shown>
      <Shown from="progress" title="Progress">
        <div className="flex max-w-md flex-col gap-5">
          <Progress detail="340 of 1,000" label="Rescanning sessions" max={1000} value={340} />
          <Progress label="Rescanning, size not known" value={null} />
        </div>
      </Shown>
      <Shown from="state" title="Empty, loading and error, for a part">
        <States />
      </Shown>
      <Shown from="state" title="For a whole page">
        <div className={PART}>
          <EmptyState action={<Button>Go to agents</Button>} isPage title="Page not found">
            The address may be incomplete.
          </EmptyState>
        </div>
      </Shown>
    </>
  );
}
