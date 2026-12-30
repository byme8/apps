import { Badge } from "@nobs/ui-kit-web/badge";
import { Checkbox } from "@nobs/ui-kit-web/checkbox";
import { List, ListRow } from "@nobs/ui-kit-web/list-row";
import { Markdown, type MarkdownComponents } from "@nobs/ui-kit-web/markdown";
import { TextLink } from "@nobs/ui-kit-web/text-link";
import type { ComponentProps } from "react";
import { useState } from "react";

import { Line, Shown } from "../Shown";

const VERSIONS = [
  { number: 14, note: "Shorter answers", author: "Ana Lima", at: "3 hours ago", size: "4.1 KB" },
  { number: 13, note: "Reads the new report", author: "Jo Park", at: "Monday", size: "4.6 KB" },
  { number: 12, note: "", author: "Ana Lima", at: "2 December", size: "4.2 KB" },
];

const TEXT = `# Report reader

You read the **weekly reports** and answer questions. See [the guide](https://example.com).

- Quote the \`report\` you used
- Say when a number is missing

1. Find the report
2. Read the totals

> Never guess a total.

##### Exceptions

A week without a report has no total.

###### Last checked in December

| Report | Pages |
| --- | --- |
| Week 51 | 12 |
| Week 52 | 9 |

\`\`\`
total = sum(week)
\`\`\`
`;

function OwnTab({ children, href }: ComponentProps<"a">) {
  return (
    <a href={href} rel="noopener noreferrer" target="_blank">
      {children}
    </a>
  );
}

const COMPONENTS: MarkdownComponents = { a: OwnTab };

function Versions() {
  const [chosen, setChosen] = useState<number[]>([14]);

  const choose = (number: number, isChosen: boolean): void => {
    setChosen((last) => (isChosen ? [...last, number] : last.filter((one) => one !== number)));
  };

  return (
    <List label="Versions">
      {VERSIONS.map(({ number, note, author, at, size }) => (
        <ListRow
          details={[author, at, size].map((detail) => (
            <span key={detail}>{detail}</span>
          ))}
          isCurrent={number === 13}
          key={number}
          lead={
            <Checkbox
              aria-label={`Compare version ${number}`}
              checked={chosen.includes(number)}
              onCheckedChange={(isChosen) => choose(number, isChosen)}
            />
          }
          note={note || <span className="text-muted-foreground">No note</span>}
          title={
            <>
              <TextLink href="#/lists" isPlain>
                Version {number}
              </TextLink>
              {number === 14 && <Badge variant="success">Current</Badge>}
            </>
          }
        />
      ))}
    </List>
  );
}

export function Lists() {
  return (
    <>
      <Shown from="list-row" title="List rows">
        <div className="w-96">
          <Versions />
        </div>
      </Shown>
      <Shown from="badge" title="Badges">
        <Line>
          <Badge>Archived</Badge>
          <Badge variant="brand">Admin</Badge>
          <Badge variant="success">Current</Badge>
          <Badge variant="warning">Withheld</Badge>
          <Badge variant="error">Erased</Badge>
        </Line>
      </Shown>
      <Shown from="text-link" title="Links">
        <Line>
          <TextLink href="#/lists">A link in text</TextLink>
          <TextLink href="#/lists" isPlain>
            A name that is a link
          </TextLink>
        </Line>
      </Shown>
      <Shown from="markdown" title="Markdown">
        <div className="max-w-3xl">
          <Markdown components={COMPONENTS} text={TEXT} />
        </div>
      </Shown>
    </>
  );
}
