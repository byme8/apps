import { useState } from "react";

type Blocked = { address: string; hosts: string[] };

export type OnHosts = (address: string, hosts: string[]) => void;

export function useBlocked(shown: string | null): [string[], OnHosts] {
  const [blocked, setBlocked] = useState<Blocked | null>(null);
  const hosts = blocked !== null && blocked.address === shown ? blocked.hosts : [];

  return [hosts, (address, named) => setBlocked({ address, hosts: named })];
}
