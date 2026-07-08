import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = new URL("..", import.meta.url).pathname;

test("package.json declares MIT license", () => {
  const pkg = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));
  assert.equal(pkg.license, "MIT");
  assert.match(pkg.repository.url, /safhandle-contract/);
});

test("CI workflow exists", () => {
  assert.ok(existsSync(join(root, ".github/workflows/ci.yml")));
});

test("network config includes safhandle fees", () => {
  const testnet = JSON.parse(readFileSync(join(root, "config/testnet.json"), "utf8"));
  assert.equal(testnet.safhandle.nameRegistrationFeeUsaf, "50000000");
  // v1 is name-only; phone linking (and its fee) is deferred to Phase 2.
  assert.equal(testnet.chainId, "safro-testnet-1");
});

test(".gitignore excludes secrets and wasm", () => {
  const gitignore = readFileSync(join(root, ".gitignore"), "utf8");
  assert.match(gitignore, /\.env/);
  assert.match(gitignore, /target/);
});
