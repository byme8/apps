const FRAME = /^<agent_message>\n([^\n]*)\n\n([\s\S]*)\n<\/agent_message>$/;
const SENDER = /of thread (\d+),/;

export function unwrapped(text: string): string {
  return FRAME.exec(text)?.[2] ?? text;
}

export function senderOf(text: string): number | undefined {
  const sender = SENDER.exec(FRAME.exec(text)?.[1] ?? "")?.[1];

  return sender === undefined ? undefined : Number(sender);
}
