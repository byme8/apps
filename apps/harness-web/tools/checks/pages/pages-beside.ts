import { mkdirSync, symlinkSync, writeFileSync } from "node:fs";
import { connect } from "node:net";
import { join } from "node:path";

import type { Browser, Page } from "../../../web/node_modules/@playwright/test";
import type { App, Room } from "../app";
import { type Case, playAll } from "../support/cases";
import { openLarge, showPage } from "../support/pages/shown";
import { same } from "../support/threads";

const SECRET = "secret";
const LONGEST_MS = 3_000;

const REFUSED = [
  "../secret.css",
  "../../secret.css",
  "%2e%2e/secret.css",
  "..%2fsecret.css",
  "..%5csecret.css",
  "%2Fetc%2Fhosts",
  "/etc/hosts",
  "1/secret.css",
  "out.css",
  "out/secret.css",
  ".env",
  ".hidden.css",
  ".hidden/plain.css",
  "%2ehidden.css",
  "data.json",
  "notes.txt",
  "more",
  "none.svg",
];

const GIVEN = ["own.css", "more/own.css", "drawing.svg"];

function around({ root, folder }: Room): void {
  mkdirSync(join(folder, "more"));
  mkdirSync(join(folder, ".hidden"));
  writeFileSync(join(root, "secret.css"), SECRET);
  symlinkSync(join(root, "secret.css"), join(folder, "out.css"));
  symlinkSync(root, join(folder, "out"));

  for (const name of [".env", ".hidden.css", ".hidden/plain.css", "data.json", "notes.txt"]) {
    writeFileSync(join(folder, name), SECRET);
  }

  writeFileSync(join(folder, "own.css"), "p {}");
  writeFileSync(join(folder, "more", "own.css"), "p {}");
  writeFileSync(join(folder, "drawing.svg"), "<svg xmlns='http://www.w3.org/2000/svg' />");
}

function answerTo(address: string, name: string): Promise<string> {
  const { hostname, port, pathname } = new URL(address);
  const path = pathname.replace(/[^/]*$/, "") + name;

  return new Promise((resolve, reject) => {
    let told = "";
    const socket = connect(Number(port), hostname);

    socket.on("connect", () => {
      socket.write(
        `GET ${path} HTTP/1.1\r\nHost: ${hostname}:${port}\r\nConnection: close\r\n\r\n`,
      );
    });

    socket.on("data", (bytes) => (told += bytes.toString()));
    socket.on("end", () => resolve(told));
    socket.on("error", reject);
    socket.setTimeout(LONGEST_MS, () => reject(new Error(`no answer for ${name}`)));
  });
}

async function gives(page: Page, app: App): Promise<string[]> {
  await showPage(page, app, "<p>first</p>");

  const address = await openLarge(page);
  const faults: string[] = [];

  for (const name of [...REFUSED, ...GIVEN]) {
    const told = await answerTo(address, name);
    const [first = ""] = told.split("\r\n", 1);
    const wanted = GIVEN.includes(name) ? "HTTP/1.1 200" : "HTTP/1.1 404";
    const hasPolicy = told.includes("Content-Security-Policy: default-src 'none'");

    faults.push(
      ...same(`the answer for ${name}`, first.trim(), wanted),
      ...same(`the policy of ${name}`, hasPolicy, true),
      ...same(`${name} tells a secret`, told.includes(SECRET), false),
    );
  }

  return faults;
}

const CASES: Case[] = [{ name: "files", start: { prepare: around }, play: gives }];

export function check(browser: Browser): Promise<string[]> {
  return playAll(browser, CASES);
}
