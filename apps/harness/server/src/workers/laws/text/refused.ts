export class Refused extends Error {
  override name = "Refused";
}

export function refuse(rule: string, reason: string): never {
  throw new Refused(`[${rule}] ${reason}`);
}
