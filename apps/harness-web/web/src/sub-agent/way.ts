type Pressed = Pick<KeyboardEvent, "key" | "altKey" | "ctrlKey" | "metaKey" | "shiftKey">;
export type Way = "back" | "start" | "end" | { by: number };

const STEP = 40;

export function wayOf(pressed: Pressed, height: number): Way | null {
  const { key, altKey, ctrlKey, metaKey, shiftKey } = pressed;
  const page = Math.max(height - STEP, STEP);

  const ways: Record<string, Way> = {
    Escape: "back",
    Home: "start",
    End: "end",
    ArrowUp: { by: -STEP },
    ArrowDown: { by: STEP },
    PageUp: { by: -page },
    PageDown: { by: page },
  };

  return altKey || ctrlKey || metaKey || shiftKey ? null : (ways[key] ?? null);
}
