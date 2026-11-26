#!/usr/bin/env bun
// Validate the subject line of a Git commit message against Conventional Commits.
// Used by the Lefthook commit-msg hook; see docs/GIT-HOOKS.md.

import { readFileSync } from "node:fs";

const TYPES = [
  "feat",
  "fix",
  "docs",
  "style",
  "refactor",
  "perf",
  "test",
  "build",
  "ci",
  "chore",
  "revert",
];
const HEADER_PATTERN = new RegExp(
  `^(${TYPES.join("|")})(?:\\(([A-Za-z0-9][A-Za-z0-9._/-]*)\\))?(!)?: (\\S.*)$`,
);
const ALLOWED_PREFIXES = ["Merge ", 'Revert "'];
const AUTOSQUASH_PREFIXES = ["fixup! ", "squash! ", "amend! "];

function fail(message) {
  console.error(`ERROR: ${message}`);
  console.error("");
  console.error("Expected: <type>(<scope>)!: <description>");
  console.error(`Types:    ${TYPES.join(", ")}`);
  console.error("");
  console.error("Examples:");
  console.error("  feat: add read-only network snapshot collector");
  console.error("  fix(windows): harden unsafe FFI boundaries");
  console.error("  docs(git-hooks): explain local checks");
  console.error("");
  console.error("See CONTRIBUTING.md and docs/GIT-HOOKS.md.");
  process.exit(1);
}

const messageFile = process.argv[2];
if (!messageFile) {
  console.error("Usage: bun scripts/validation/check-commit-message.mjs <commit-message-file>");
  process.exit(2);
}

let text;
try {
  text = readFileSync(messageFile, "utf8").replace(/^\uFEFF/, "");
} catch (error) {
  console.error(`ERROR: cannot read commit message file: ${messageFile}`);
  console.error(error instanceof Error ? error.message : String(error));
  process.exit(2);
}

// Git strips leading blank lines and comments after the hook runs, so skip
// them here to validate the line that will become the commit subject.
const subject =
  text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .find((line) => line.length > 0 && !line.startsWith("#")) ?? "";

if (!subject) {
  fail("the commit message is empty");
}

const isAllowedPrefix = ALLOWED_PREFIXES.some(
  (prefix) => subject.startsWith(prefix) && subject.length > prefix.length,
);
if (isAllowedPrefix) {
  process.exit(0);
}

for (const prefix of AUTOSQUASH_PREFIXES) {
  if (!subject.startsWith(prefix)) {
    continue;
  }
  const remainder = subject.slice(prefix.length).trim();
  if (remainder && HEADER_PATTERN.test(remainder)) {
    process.exit(0);
  }
  fail(`invalid autosquash commit message: ${subject}`);
}

if (!HEADER_PATTERN.test(subject)) {
  fail(`not a Conventional Commit: ${subject}`);
}
