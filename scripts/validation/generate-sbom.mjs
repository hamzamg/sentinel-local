// Generate a local CycloneDX-style inventory from Cargo.lock and bun.lock.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

const root = resolve(import.meta.dirname, "../..");
const output = process.argv[2] ?? resolve(root, "reports/sbom/sentinel-local.cdx.json");
const cargoLock = readFileSync(resolve(root, "Cargo.lock"), "utf8");
const bunLockText = readFileSync(resolve(root, "apps/desktop/bun.lock"), "utf8");
const packageJson = JSON.parse(
  readFileSync(resolve(root, "apps/desktop/package.json"), "utf8"),
);

const bunLock = bunLockText;
const bunPackageEntries = [];
for (const match of bunLock.matchAll(/^\s*"([^"]+)":\s*\["([^"]+)"/gm)) {
  bunPackageEntries.push([match[1], match[2]]);
}

const components = [];
for (const block of cargoLock.split("[[package]]").slice(1)) {
  const name = block.match(/^name = "([^"]+)"/m)?.[1];
  const version = block.match(/^version = "([^"]+)"/m)?.[1];
  if (name && version) {
    components.push({
      type: "library",
      name,
      version,
      purl: `pkg:cargo/${name}@${version}`,
    });
  }
}
for (const [key, descriptor] of bunPackageEntries) {
  const at = descriptor.lastIndexOf("@");
  if (at <= 0) {
    continue;
  }
  const name = descriptor.slice(0, at);
  const version = descriptor.slice(at + 1);
  if (!name || !version || key.includes("workspaces/")) {
    continue;
  }
  components.push({
    type: "library",
    name,
    version,
    purl: `pkg:npm/${name.replace(/^@/, "%40")}@${version}`,
  });
}

components.sort((left, right) =>
  `${left.purl}`.localeCompare(`${right.purl}`),
);
const bom = {
  bomFormat: "CycloneDX",
  specVersion: "1.5",
  version: 1,
  metadata: {
    timestamp: new Date().toISOString(),
    tools: [{ vendor: "Sentinel Local", name: "generate-sbom", version: "1" }],
    component: {
      type: "application",
      name: "Sentinel Local",
      version: packageJson.version,
    },
  },
  components,
};
mkdirSync(dirname(output), { recursive: true });
writeFileSync(output, JSON.stringify(bom, null, 2) + "\n", "utf8");
console.log(`SBOM written: ${output} (${components.length} components)`);
