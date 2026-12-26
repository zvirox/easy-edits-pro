// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
// XP2 confinement gate: OS-specific code (`cfg(unix)`, `/dev/shm`,
// `XDG_RUNTIME_DIR`, raw Linux paths) belongs in `crates/saturn-platform`.
// Files listed in BASELINE predate the gate and are grandfathered until their
// XP3 ports land; any NEW file (or new pattern in a baselined file's module
// tree outside src) fails. Shrinking the baseline is always welcome.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const PATTERNS = [/cfg\(unix\)/, /\/dev\/shm/, /XDG_RUNTIME_DIR/];

const BASELINE = new Set([
  "apps/saturn-tauri/src/commands/agent.rs",
  "apps/saturn-tauri/src/main.rs",
  "crates/saturn-audio-dsp/src/lib.rs",
  "crates/saturn-audio-dsp/src/sandbox.rs",
  "crates/saturn-audio-dsp/src/shm_ring.rs",
  "crates/saturn-control/src/lib.rs",
  "crates/saturn-control/src/provenance.rs",
  "crates/saturn-control/src/uds.rs",
  "crates/saturn-core/src/local_control.rs",
  "crates/saturn-mcp/src/lib.rs",
  "crates/saturn-mcp/src/server.rs",
  "crates/saturn-mcp/src/starship_bridge.rs",
  "crates/saturn-plugin-worker/src/main.rs",
  "crates/saturn-render/src/frame_extractor.rs",
  "crates/saturn-render/src/plugin_element.rs",
]);

const ROOTS = ["crates", "apps/saturn-tauri/src"];
const violations = [];

function visit(dir, rel) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const path = join(dir, entry.name);
    const relative = rel ? `${rel}/${entry.name}` : entry.name;
    if (entry.isDirectory()) {
      if (entry.name === "target" || entry.name === "node_modules") continue;
      if (relative === "crates/saturn-platform") continue;
      // Only scan Rust sources under src/ trees.
      if (relative.includes("/tests") || relative.endsWith("tests")) continue;
      visit(path, relative);
    } else if (entry.name.endsWith(".rs")) {
      if (BASELINE.has(relative)) continue;
      const text = readFileSync(path, "utf8");
      for (const pattern of PATTERNS) {
        if (pattern.test(text)) {
          violations.push(`${relative}: matches ${pattern}`);
          break;
        }
      }
    }
  }
}

for (const root of ROOTS) {
  try {
    visit(root, root);
  } catch {
    // Root missing in a partial checkout; nothing to scan.
  }
}

if (violations.length > 0) {
  console.error(
    "Platform confinement check failed: OS-specific code outside crates/saturn-platform:",
  );
  for (const violation of violations) console.error(`  ${violation}`);
  console.error(
    "Move the code into saturn-platform (XP2) or extend the baseline with a tracked reason.",
  );
  process.exitCode = 1;
} else {
  console.log(
    `Platform confinement check passed (${BASELINE.size} baselined files grandfathered until XP3 ports).`,
  );
}
