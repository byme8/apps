function leftOut(): never {
  throw new Error(
    "this part of the diff library is left out of the build; see vite.js of the UI kit",
  );
}

export const themes = { getTheme: () => undefined };
export const LiveTokenizer = leftOut;
export const codeToTokens = leftOut;
export const isSupportedLanguage = leftOut;
export const registerLanguages = leftOut;
export const createOnigurumaEngine = leftOut;
export default leftOut;
