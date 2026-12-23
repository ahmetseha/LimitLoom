import hooks from "eslint-plugin-react-hooks";
import tseslint from "typescript-eslint";

const literal = (pattern, message) => ({ selector: `:matches(Literal[value=/${pattern}/], TemplateElement[value.raw=/${pattern}/])`, message });

export default tseslint.config(
  { ignores: ["dist", "node_modules", "src-tauri", ".toolchain", "src/bridge/contract.ts"] },
  ...tseslint.configs.strict,
  {
    files: ["src/**/*.{ts,tsx}", "tests/**/*.ts"],
    plugins: { "react-hooks": hooks },
    rules: {
      ...hooks.configs.recommended.rules,
      "@typescript-eslint/no-non-null-assertion": "off",
      "@typescript-eslint/no-invalid-void-type": "off",
    },
  },
  {
    // Visual values live in src/design/tokens only.
    files: ["src/{app,design,features,pages}/**/*.{ts,tsx}"],
    ignores: ["**/*.test.*"],
    rules: {
      "no-restricted-syntax": [
        "error",
        literal("#[0-9a-fA-F]{3,8}\\b", "Use a semantic color token."),
        literal("-\\[[0-9.]+px\\]", "Use the spacing scale or a component token."),
        literal("\\b(bg|text|border)-(red|green|blue|gray|slate|zinc|teal|amber|white|black)\\b", "Use a semantic color token."),
      ],
    },
  },
  { files: ["src/test/**"], rules: { "@typescript-eslint/no-empty-function": "off", "@typescript-eslint/prefer-promise-reject-errors": "off" } },
);
