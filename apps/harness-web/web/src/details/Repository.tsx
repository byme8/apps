import { FileDiffIcon, GitBranchIcon, GlobeIcon } from "lucide-react";

import { intend, intendHere } from "../link/store";
import type { Repo, Web } from "../link/types";
import { GitHubIcon } from "./GitHubIcon";
import { Row } from "./Row";
import { SECTION } from "./rows";

const SHOW_IN_GIT = "Show the changes in Git";

function changesOf(files: number): string {
  if (files === 0) {
    return "No changes";
  }

  return files === 1 ? "1 file changed" : `${files} files changed`;
}

function Changes({ repo: { files, added, removed, opensGit } }: { repo: Repo }) {
  const said = changesOf(files);

  const lines = added + removed > 0 && (
    <span className="flex shrink-0 gap-1.5 font-normal text-small tabular-nums">
      <span className="text-[var(--success)]">+{added}</span>
      <span className="text-destructive-foreground">-{removed}</span>
    </span>
  );

  if (!opensGit) {
    return (
      <Row aside={lines} icon={<FileDiffIcon />}>
        {said}
      </Row>
    );
  }

  return (
    <Row
      aside={lines}
      icon={<FileDiffIcon />}
      label={`${said}, +${added} -${removed}. ${SHOW_IN_GIT}`}
      onPress={() => intendHere((thread) => ({ kind: "openChanges", thread }))}
      tip={SHOW_IN_GIT}
    >
      {said}
    </Row>
  );
}

function WebPage({ web: { site, url, isGithub } }: { web: Web }) {
  return (
    <Row
      icon={isGithub ? <GitHubIcon /> : <GlobeIcon />}
      onPress={() => intend({ kind: "openLink", url })}
      tip={url}
    >
      {`Open on ${site}`}
    </Row>
  );
}

export function Repository({ repo }: { repo: Repo }) {
  return (
    <div className={SECTION}>
      <Row icon={<GitBranchIcon />} tip={repo.branch}>
        {repo.branch}
      </Row>
      <Changes repo={repo} />
      {repo.web && <WebPage web={repo.web} />}
    </div>
  );
}
