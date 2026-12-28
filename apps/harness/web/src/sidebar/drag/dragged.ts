import { create } from "zustand";

export const useDragged = create<{ key: string | null }>()(() => ({ key: null }));

export function setDragged(key: string | null): void {
  useDragged.setState({ key });
}
