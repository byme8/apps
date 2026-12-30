import { Badge } from "@nobs/ui-kit-web/badge";
import { Button } from "@nobs/ui-kit-web/button";
import { Crumb, Crumbs, Fact, Facts, PageHead } from "@nobs/ui-kit-web/page-head";
import { PanelSection } from "@nobs/ui-kit-web/panel-section";
import { Tab, Tabs } from "@nobs/ui-kit-web/tabs";
import { TextLink } from "@nobs/ui-kit-web/text-link";
import { useState } from "react";

import { Shown } from "../Shown";

const TABS: [string, number | string | undefined][] = [
  ["Context", undefined],
  ["Sessions", "1,204"],
  ["Documents", 7],
];

function Head() {
  return (
    <PageHead
      actions={
        <>
          <Button>Compare versions</Button>
          <Button variant="default">Edit context</Button>
        </>
      }
      crumbs={
        <Crumbs>
          <Crumb href="#/pages">Agents</Crumb>
          <Crumb href="#/pages">Research</Crumb>
        </Crumbs>
      }
      description="Reads the weekly reports and answers questions about them."
      title={
        <>
          Report reader <Badge>Archived</Badge>
        </>
      }
    >
      <Facts>
        <Fact label="Maintainers">
          <TextLink href="#/pages">Ana Lima</TextLink>, Jo Park
        </Fact>
        <Fact label="Version">14</Fact>
        <Fact label="Updated">3 hours ago</Fact>
      </Facts>
    </PageHead>
  );
}

function LinkedTabs() {
  const [open, setOpen] = useState("Context");

  return (
    <Tabs label="Agent">
      {TABS.map(([name, count]) => (
        <Tab
          aria-current={name === open ? "page" : undefined}
          href="#/pages"
          key={name}
          onClick={() => setOpen(name)}
          {...(count === undefined ? {} : { count })}
        >
          {name}
        </Tab>
      ))}
    </Tabs>
  );
}

export function Pages() {
  return (
    <>
      <Head />
      <Shown from="tabs" title="Tabs">
        <LinkedTabs />
      </Shown>
      <Shown from="panel-section" title="Side panel section">
        <div className="w-72 rounded-xl border border-border bg-card">
          <PanelSection count={3} title="Versions">
            Version 14 is the current one.
          </PanelSection>
          <PanelSection count={12} isOpenAtFirst={false} title="Sessions">
            Twelve sessions used this version.
          </PanelSection>
        </div>
      </Shown>
    </>
  );
}
