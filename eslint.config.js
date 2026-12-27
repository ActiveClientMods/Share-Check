import js from "@eslint/js";
import { defineConfig } from "eslint/config";
import jsdoc from "eslint-plugin-jsdoc";
import svelte from "eslint-plugin-svelte";
import tsdoc from "eslint-plugin-tsdoc";
import tseslint from "typescript-eslint";
import svelteConfig from "./svelte.config.js";

/** TSDoc tags that eslint-plugin-jsdoc does not know by default. */
const TSDOC_TAGS = ["remarks", "packageDocumentation", "typeParam", "defaultValue", "privateRemarks"];

export default defineConfig(
  {
    ignores: [
      "dist/",
      "target/",
      "node_modules/",
      "tests/out/",
      "src-tauri/gen/",
      "src/backend/generated/",
      "src/paraglide/",
      ".claude/",
    ],
  },
  {
    files: ["**/*.ts", "**/*.svelte"],
    extends: [
      js.configs.recommended,
      tseslint.configs.strictTypeChecked,
      tseslint.configs.stylisticTypeChecked,
      jsdoc.configs["flat/recommended-typescript-error"],
    ],
    languageOptions: {
      parserOptions: {
        projectService: true,
        tsconfigRootDir: import.meta.dirname,
        extraFileExtensions: [".svelte"],
      },
    },
    plugins: { tsdoc },
    settings: { jsdoc: { mode: "typescript", tagNamePreference: { template: "typeParam" } } },
    rules: {
      "@typescript-eslint/no-deprecated": "error",
      "@typescript-eslint/restrict-template-expressions": ["error", { allowNumber: true }],
      "tsdoc/syntax": "error",

      // Every function, method, class, constructor and accessor is documented, also private ones.
      "jsdoc/require-jsdoc": [
        "error",
        {
          publicOnly: false,
          checkConstructors: true,
          checkGetters: true,
          checkSetters: true,
          require: {
            ClassDeclaration: true,
            FunctionDeclaration: true,
            MethodDefinition: true,
            ArrowFunctionExpression: false,
            FunctionExpression: false,
          },
          contexts: [
            "TSInterfaceDeclaration",
            "TSTypeAliasDeclaration",
            "ExportNamedDeclaration > VariableDeclaration",
            "TSInterfaceBody > TSPropertySignature",
            "TSTypeAliasDeclaration > TSTypeLiteral > TSPropertySignature",
            "TSTypeAliasDeclaration > TSUnionType > TSTypeLiteral > TSPropertySignature",
          ],
        },
      ],
      // Destructured parameters are documented by their type, not property by property.
      "jsdoc/require-param": ["error", { checkDestructured: false }],
      "jsdoc/check-param-names": ["error", { checkDestructured: false }],
      "jsdoc/require-description": ["error", { contexts: ["any"] }],
      "jsdoc/require-hyphen-before-param-description": ["error", "always"],
      "jsdoc/require-throws": "error",
      "jsdoc/require-throws-description": "error",
      "jsdoc/require-throws-type": "off",
      "jsdoc/check-tag-names": ["error", { definedTags: TSDOC_TAGS }],
      "jsdoc/tag-lines": ["error", "any", { startLines: 1 }],
    },
  },
  svelte.configs.recommended,
  svelte.configs.prettier,
  {
    files: ["**/*.svelte", "**/*.svelte.ts"],
    languageOptions: { parserOptions: { parser: tseslint.parser, svelteConfig } },
    // TypeScript checks this and knows what the browser has, as in the other files
    rules: { "no-undef": "off" },
  },
  { files: ["**/*.js"], extends: [js.configs.recommended] },
);
