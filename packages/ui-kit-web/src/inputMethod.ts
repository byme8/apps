type Pressed = Pick<KeyboardEvent, "isComposing" | "keyCode">;

const BY_THE_INPUT_METHOD = 229;

export function isOfInputMethod({ isComposing, keyCode }: Pressed): boolean {
  return isComposing || keyCode === BY_THE_INPUT_METHOD;
}
