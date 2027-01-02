const FRAME = /^<(agent_message|apparatus_task|worker_report)>\n([^\n]*)\n\n([\s\S]*)\n<\/\1>$/;
const SENDER = /of thread (\d+),/;

export function unwrapped(text: string): string {
  return FRAME.exec(text)?.[3] ?? text;
}

export function isReport(text: string): boolean {
  return FRAME.exec(text)?.[1] === "worker_report";
}

export function senderOf(text: string): number | undefined {
  const sender = SENDER.exec(FRAME.exec(text)?.[2] ?? "")?.[1];

  return sender === undefined ? undefined : Number(sender);
}
