import { Badge } from "@nobs/ui-kit-web/badge";
import { Button } from "@nobs/ui-kit-web/button";
import {
  Table,
  TableActions,
  TableCell,
  TableColumn,
  TableName,
  TableNothing,
  TableRow,
} from "@nobs/ui-kit-web/table";
import { TextLink } from "@nobs/ui-kit-web/text-link";

import { Shown } from "../Shown";

type Session = { title: string; level: number; agent: string; entries: number; at: string };

const SESSIONS: Session[] = [
  { title: "Quarterly report", level: 0, agent: "Report reader", entries: 1204, at: "Today" },
  { title: "Check the totals", level: 1, agent: "Report reader", entries: 86, at: "Today" },
  { title: "Look up the rates", level: 2, agent: "Finder", entries: 12, at: "Today" },
  { title: "Onboarding notes", level: 0, agent: "Writer", entries: 310, at: "Yesterday" },
];

const MEMBERS = [
  { name: "Ana Lima", mail: "ana@example.com", role: "Admin", seen: "2 minutes ago" },
  { name: "Jo Park", mail: "jo@example.com", role: "Member", seen: null },
];

function Sessions() {
  return (
    <Table
      head={
        <>
          <TableColumn>Session</TableColumn>
          <TableColumn>Agent</TableColumn>
          <TableColumn isNumber>Entries</TableColumn>
          <TableColumn>Started</TableColumn>
        </>
      }
      label="Sessions"
    >
      {SESSIONS.map(({ title, level, agent, entries, at }) => (
        <TableRow key={title}>
          <TableName level={level}>
            <TextLink href="#/tables" isPlain>
              {title}
            </TextLink>
          </TableName>
          <TableCell>{agent}</TableCell>
          <TableCell isNumber>{entries}</TableCell>
          <TableCell isMuted>{at}</TableCell>
        </TableRow>
      ))}
    </Table>
  );
}

function Members() {
  return (
    <Table
      head={
        <>
          <TableColumn>Name</TableColumn>
          <TableColumn>Email</TableColumn>
          <TableColumn>Role</TableColumn>
          <TableColumn>Last seen</TableColumn>
          <TableColumn>
            <span className="sr-only">Actions</span>
          </TableColumn>
        </>
      }
      label="Members"
    >
      {MEMBERS.map(({ name, mail, role, seen }) => (
        <TableRow key={mail}>
          <TableName>{name}</TableName>
          <TableCell isMuted>{mail}</TableCell>
          <TableCell>
            <Badge variant={role === "Admin" ? "brand" : "neutral"}>{role}</Badge>
          </TableCell>
          <TableCell isMuted={seen === null}>{seen ?? "Never"}</TableCell>
          <TableActions>
            <Button variant="ghost">Change role</Button>
            <Button variant="ghost-muted">Remove</Button>
          </TableActions>
        </TableRow>
      ))}
    </Table>
  );
}

function Narrow() {
  return (
    <div className="w-96">
      <Sessions />
    </div>
  );
}

function Nothing() {
  return (
    <Table
      head={
        <>
          <TableColumn>Document</TableColumn>
          <TableColumn>Updated</TableColumn>
        </>
      }
      label="Documents"
    >
      <TableNothing columns={2}>No documents yet.</TableNothing>
    </Table>
  );
}

export function Tables() {
  return (
    <>
      <Shown from="table" title="Rows as a tree">
        <Sessions />
      </Shown>
      <Shown from="table" title="Row actions and badges">
        <Members />
      </Shown>
      <Shown from="table" title="Too narrow: scrolls sideways">
        <Narrow />
      </Shown>
      <Shown from="table" title="Empty">
        <Nothing />
      </Shown>
    </>
  );
}
