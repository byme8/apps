import { RequestError } from "../../../protocol";
import type { Known } from "../../provider";
import { comparedTurns, cutsForFork } from "../history/compare";
import type { Link } from "../link/link";
import { type Account, accountRead, anything, configRead, threadOpened } from "../link/types";
import { ABOUT_HARNESS } from "../../tools/texts";
import { rulesFor } from "../rules/rules";
import { type Begun, forkAtFinished, resumeWhenFree } from "./elsewhere";
import type { HarnessServers } from "./harness";

export const NO_ENDLESS_RETRIES = { "features.unbounded_connection_retries": false };

const CLIENT = { name: "harness", title: "Harness", version: "0.1.0" };
const CAPABILITIES = { experimentalApi: true, requestAttestation: false };

export async function greet(link: Link): Promise<Account> {
  const greeting = { clientInfo: CLIENT, capabilities: CAPABILITIES };

  await link.request("initialize", greeting, anything);
  link.notify("initialized");

  const asked = { refreshToken: false };
  const { account, requiresOpenaiAuth } = await link.request("account/read", asked, accountRead);

  if (!account && requiresOpenaiAuth) {
    throw new RequestError("signIn", "Codex has no account to work with.");
  }

  return account;
}

type Opening = {
  link: Link;
  cwd: string;
  servers: HarnessServers;
  known?: Known | undefined;
  isFork: boolean;
};

async function settingsFor({ link, cwd, servers }: Opening) {
  const { config } = await link.request("config/read", { cwd }, configRead);

  const rules = await rulesFor(cwd, config);
  const ours = await servers.settingsBeside(Object.keys(config.mcp_servers ?? {}));
  const about = [ABOUT_HARNESS, ...servers.about, rules.developerInstructions].filter(Boolean);

  return {
    developerInstructions: about.join("\n\n"),
    config: { ...rules.config, ...NO_ENDLESS_RETRIES, ...ours },
  };
}

async function startNew(opening: Opening): Promise<Begun> {
  const settings = await settingsFor(opening);
  const opened = await opening.link.request("thread/start", settings, threadOpened);

  opening.servers.isTold = true;

  return { opened };
}

async function goOn(opening: Opening, known: Known): Promise<Begun> {
  const { link, cwd } = opening;
  const found = await comparedTurns(link, known);

  if (!found) {
    return startNew(opening);
  }

  const settings = await settingsFor(opening);
  const params = { threadId: known.session, excludeTurns: true, cwd, ...settings };

  return { found, opened: await resumeWhenFree(link, params) };
}

async function fork(opening: Opening, known: Known): Promise<Begun> {
  const { link, cwd } = opening;
  const cuts = await cutsForFork(link, known);

  if (cuts.length === 0) {
    return startNew(opening);
  }

  const settings = await settingsFor(opening);
  const params = { threadId: known.session, excludeTurns: true, cwd, ...settings };

  return (await forkAtFinished(link, params, cuts)) ?? startNew(opening);
}

function begun(opening: Opening): Promise<Begun> {
  const { known, isFork } = opening;

  if (!known) {
    return startNew(opening);
  }

  return isFork ? fork(opening, known) : goOn(opening, known);
}

export async function openThread(opening: Opening): Promise<Begun> {
  const thread = await begun(opening);

  await opening.servers.requireClosed(opening.link, thread.opened.thread.id);

  return thread;
}
