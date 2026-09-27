#!/usr/bin/env python3
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
RUST_FILES = sorted(ROOT.glob("crates/**/*.rs"))


def fail(message: str) -> None:
    print(f"WAVE7 AUTHORITY AUDIT: FAIL - {message}", file=sys.stderr)
    raise SystemExit(1)


def count(pattern: str) -> int:
    expression = re.compile(pattern)
    return sum(len(expression.findall(path.read_text())) for path in RUST_FILES)


def main() -> None:
    debris = [
        path
        for path in ROOT.rglob("*")
        if path.is_file() and path.suffix in {".orig", ".rej"}
    ]
    if debris:
        fail(f"patch debris remains: {debris[0].relative_to(ROOT)}")

    if count(r"\bpub struct DefinitionRegistry\b") != 1:
        fail("DefinitionRegistry must have exactly one structural owner")
    if count(r"\bpub struct SystemGraph\b") != 1:
        fail("SystemGraph must have exactly one structural owner")
    if count(r"\bpub struct AgentBuilder\b") != 1:
        fail("AgentBuilder must remain one bounded orchestration surface")

    compiler = "\n".join(path.read_text() for path in ROOT.glob("crates/smi-compiler/**/*.rs"))
    runtime = "\n".join(path.read_text() for path in ROOT.glob("crates/smi-runtime/**/*.rs"))
    cli_agent = (ROOT / "crates/smi-cli/src/agent.rs").read_text()
    graph = (ROOT / "crates/smi-ir/src/graph.rs").read_text()

    if "smi_runtime" in compiler:
        fail("smi-compiler references smi-runtime")
    if "smi_compiler" in runtime:
        fail("smi-runtime references smi-compiler")
    if "BuildRequest" in runtime or "AgentBuilder" in runtime:
        fail("builder/construction semantics leaked into runtime")
    if "RejectEffects" not in cli_agent:
        fail("AI simulation no longer proves effect rejection")
    if "let mut candidate = graph.clone();" not in graph:
        fail("GraphDelta application no longer visibly uses a private clone")

    joined = "\n".join(path.read_text() for path in RUST_FILES)
    approved_clippy = {
        "crates/smi-compiler/tests/verifier.rs",
        "crates/smi-ir/src/core_ir/program.rs",
        "crates/smi-ir/src/module_manifest.rs",
    }
    clippy_suppressions = {
        str(path.relative_to(ROOT))
        for path in RUST_FILES
        if "#[allow(clippy::" in path.read_text()
    }
    if clippy_suppressions != approved_clippy:
        fail(
            "Clippy suppression set changed: "
            f"expected {sorted(approved_clippy)}, found {sorted(clippy_suppressions)}"
        )
    if re.search(r"\bunsafe\s*\{", joined):
        fail("unsafe block exists despite workspace unsafe-code prohibition")

    active = sorted((ROOT / "docs/plans/active").glob("*.md"))
    if [path.name for path in active] != ["WAVE-7.md"]:
        fail(f"expected exactly WAVE-7.md active, found {[path.name for path in active]}")
    if list(ROOT.glob("**/WAVE-8.md")):
        fail("Wave 8 exists even though Builder R1 ends at Wave 7")

    handoff_path = ROOT / "docs/agent-workflow/R1_FRESH_AGENT_HANDOFF.md"
    if not handoff_path.is_file():
        fail("fresh-agent handoff is missing")
    handoff = handoff_path.read_text()
    required_handoff_anchors = (
        "AGENTS.md",
        "ARCHITECTURE.md",
        "docs/status/CURRENT.md",
        "docs/plans/ROADMAP_R1.md",
        "DefinitionRegistry",
        "SystemGraph",
        "GraphDelta",
        "ToolsmithRequired",
        "./scripts/qualify-r1.sh",
        "no planned Wave 8",
    )
    missing = [anchor for anchor in required_handoff_anchors if anchor not in handoff]
    if missing:
        fail(f"fresh-agent handoff is missing required anchors: {missing}")

    print("WAVE7 AUTHORITY AUDIT: PASS")


if __name__ == "__main__":
    main()
