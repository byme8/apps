import stylistic from "@stylistic/eslint-plugin";
import reactHooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

const DECLARED = ["const", "let"];
const DECLARED_ON_ONE_LINE = ["singleline-const", "singleline-let"];
const SPACED = [
  "if",
  "for",
  "while",
  "do",
  "switch",
  "try",
  { selector: ":not(SwitchCase)", lineMode: "multiline" },
];

const paddingLines = [
  { blankLine: "always", prev: "import", next: "*" },
  { blankLine: "always", prev: DECLARED, next: "*" },
  { blankLine: "any", prev: DECLARED_ON_ONE_LINE, next: DECLARED_ON_ONE_LINE },
  { blankLine: "always", prev: "*", next: ["return", ...SPACED] },
  { blankLine: "always", prev: SPACED, next: "*" },
  { blankLine: "any", prev: "import", next: "import" },
];

const memberLines = [
  { blankLine: "always", prev: "*", next: "method" },
  { blankLine: "always", prev: "method", next: "*" },
];

const severalFromLiteral = {
  selector:
    "VariableDeclarator[id.type='ArrayPattern'] > .init:matches(ArrayExpression, TSAsExpression)",
  message: "Declare one value per line instead of destructuring an array literal.",
};

const hashPrivate = {
  selector: "PrivateIdentifier",
  message: "Mark a private member with the private keyword, not a # name.",
};

const hookRules = Object.fromEntries(
  Object.keys(reactHooks.configs.flat["recommended-latest"].rules).map((name) => [name, "error"]),
);

export default [
  {
    files: ["**/*.{ts,tsx}"],
    languageOptions: { parser: tseslint.parser },
    linterOptions: { noInlineConfig: true },
    plugins: { "@stylistic": stylistic },
    rules: {
      "@stylistic/padding-line-between-statements": ["error", ...paddingLines],
      "@stylistic/lines-between-class-members": ["error", { enforce: memberLines }],
      "@stylistic/max-len": ["error", { code: 100, tabWidth: 2, ignoreUrls: true }],
      "@stylistic/multiline-ternary": ["error", "never"],
      curly: ["error", "all"],
      "no-nested-ternary": "error",
      "one-var": ["error", "never"],
      "max-params": ["error", 3],
      "max-lines-per-function": ["error", 40],
      "no-restricted-syntax": ["error", severalFromLiteral, hashPrivate],
    },
  },
  {
    files: ["**/harness/web/**/*.{ts,tsx}", "packages/**/*.{ts,tsx}"],
    plugins: { "react-hooks": reactHooks },
    rules: hookRules,
  },
];
