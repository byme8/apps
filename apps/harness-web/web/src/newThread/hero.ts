import { useSeen } from "../link/store";

export function useIsHero(): boolean {
  const isDraft = useSeen(({ head }) => head?.isDraft ?? false);
  const isEmpty = useSeen(({ order }) => order.length === 0);
  const hasTrouble = useSeen(({ standing }) => standing.trouble !== null);

  return isDraft && isEmpty && !hasTrouble;
}
