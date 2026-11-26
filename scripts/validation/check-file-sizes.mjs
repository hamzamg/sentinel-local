// Enforce the module-size policy documented in CONTRIBUTING.md.
// This is a review trigger: split by responsibility, not by arbitrary lines.
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { extname, resolve } from "node:path";

const root = resolve(import.meta.dirname, "../..");
const policy = JSON.parse(
  readFileSync(resolve(root, "scripts/validation/file-size-policy.json"), "utf8"),
);
const allowlist = JSON.parse(
  readFileSync(resolve(root, "scripts/validation/file-size-allowlist.json"), "utf8"),
);
const allowByPath = new Map(allowlist.map((entry) => [entry.path.replaceAll("\\", "/"), entry]));
const files = execFileSync("git", ["ls-files"], { cwd: root, encoding: "utf8" })
  .split(/\r?\n/)
  .filter(Boolean)
  .filter((file) => policy.extensions.includes(extname(file)));

const today = new Date().toISOString().slice(0, 10);
const warnings = [];
const failures = [];
const expired = [];

for (const file of files) {
  const extension = extname(file);
  const soft = policy.soft[extension];
  const hard = policy.hard[extension];
  if (!soft || !hard) {
    continue;
  }
  if (!existsSync(resolve(root, file))) {
    continue;
  }
  const text = readFileSync(resolve(root, file), "utf8");
  const lines = text.length === 0 ? 0 : text.split("\n").length;
  const key = file.replaceAll("\\", "/");
  const exception = allowByPath.get(key);
  if (lines > soft) {
    warnings.push(`${file}: ${lines} lines (soft ${soft})`);
  }
  if (lines > hard) {
    if (!exception) {
      failures.push(`${file}: ${lines} lines (hard ${hard})`);
    } else if (exception.expires < today) {
      expired.push(`${file}: exception expired ${exception.expires}`);
    }
  }
}

for (const warning of warnings) {
  console.warn(`WARN  ${warning}`);
}
for (const failure of failures) {
  console.error(`FAIL  ${failure}`);
}
for (const entry of expired) {
  console.error(`FAIL  ${entry}`);
}

const active = allowlist.filter((entry) => entry.expires >= today).length;
console.log(
  `Checked ${files.length} tracked source files; ${warnings.length} soft warnings, ${failures.length} hard failures, ${active} active exceptions.`,
);

if (failures.length || expired.length) {
  process.exitCode = 1;
}
