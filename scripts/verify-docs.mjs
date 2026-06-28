#!/usr/bin/env node
/**
 * Validates required open-source documentation files exist and contain key sections.
 */
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const root = new URL("..", import.meta.url).pathname;

const requiredFiles = [
  "LICENSE",
  "README.md",
  "CONTRIBUTING.md",
  "SECURITY.md",
  "CODE_OF_CONDUCT.md",
  "CHANGELOG.md",
  ".github/pull_request_template.md",
  ".github/ISSUE_TEMPLATE/bug_report.yml",
  ".github/ISSUE_TEMPLATE/feature_request.yml",
  ".github/ISSUE_TEMPLATE/contract_spec.yml",
  ".github/ISSUE_TEMPLATE/config.yml",
  "config/testnet.json",
  "config/mainnet.json",
  "docs/README.md",
  "docs/HOW_IT_WORKS.md",
  "docs/ARCHITECTURE.md",
  "docs/CONTRACT_API.md",
  "docs/NAME_RULES.md",
  "docs/FEES_AND_GOVERNANCE.md",
  "docs/PHONE_LINKING.md",
  "docs/ANTI_SQUATTING.md",
  "docs/STATE_SCHEMA.md",
  "docs/DEPLOYMENT.md",
  "docs/MIGRATION.md",
  "docs/SECURITY_MODEL.md",
  "docs/ROADMAP.md",
];

const contentChecks = [
  {
    file: "LICENSE",
    includes: ["MIT License", "Copyright (c) 2026 Safrochain"],
  },
  {
    file: "README.md",
    includes: ["SafHandle", "MIT", "SECURITY.md", "CONTRIBUTING.md", "HOW_IT_WORKS.md", "safhandle-sdk"],
  },
  {
    file: "docs/HOW_IT_WORKS.md",
    includes: ["john.saf", "50 SAF", "addr_safro"],
  },
  {
    file: "docs/FEES_AND_GOVERNANCE.md",
    includes: ["50000000", "100000000", "dev module wallet"],
  },
  {
    file: "docs/CONTRACT_API.md",
    includes: ["register_name", "link_phone", "get_address"],
  },
  {
    file: "SECURITY.md",
    includes: ["security@safrochain.com", "Do not open a public GitHub issue"],
  },
];

let failed = false;

for (const file of requiredFiles) {
  const path = join(root, file);
  if (!existsSync(path)) {
    console.error(`Missing required file: ${file}`);
    failed = true;
  }
}

for (const { file, includes } of contentChecks) {
  const path = join(root, file);
  if (!existsSync(path)) continue;
  const content = readFileSync(path, "utf8");
  for (const needle of includes) {
    if (!content.includes(needle)) {
      console.error(`${file}: missing expected content "${needle}"`);
      failed = true;
    }
  }
}

if (failed) {
  process.exit(1);
}

console.log("Documentation verification passed.");
