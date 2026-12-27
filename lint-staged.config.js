/**
 * Checks staged files before each commit (run by the husky pre-commit hook).
 *
 * Formatting is fixed and staged again. Lint and type errors stop the commit. Clippy and the
 * tests take longer and run in CI.
 *
 * @type {import("lint-staged").Configuration}
 */
export default {
  "*.{ts,js,svelte}": ["prettier --write", "bun --bun eslint --max-warnings=0 --no-warn-ignored"],
  "*.{css,html,json,yml,yaml}": "prettier --write",
  "*.{ts,svelte}": () => "bun run typecheck",
  "*.rs": () => "cargo fmt --all",
};
