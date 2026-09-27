#!/usr/bin/env python3
from pathlib import Path
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
CRATES = {
    "smi-ir": ROOT / "crates/smi-ir/Cargo.toml",
    "smi-compiler": ROOT / "crates/smi-compiler/Cargo.toml",
    "smi-runtime": ROOT / "crates/smi-runtime/Cargo.toml",
    "smi-cli": ROOT / "crates/smi-cli/Cargo.toml",
}

ALLOWED = {
    "smi-ir": set(),
    "smi-compiler": {"smi-ir"},
    "smi-runtime": {"smi-ir"},
    "smi-cli": {"smi-ir", "smi-compiler", "smi-runtime"},
}
SMI_IR_ALLOWED_EXTERNAL = {"serde", "serde_json", "sha2"}

errors = []
for crate, manifest in CRATES.items():
    with manifest.open("rb") as handle:
        data = tomllib.load(handle)
    deps = set(data.get("dependencies", {}))
    workspace_deps = {dep for dep in deps if dep.startswith("smi-")}
    illegal = workspace_deps - ALLOWED[crate]
    if illegal:
        errors.append(f"{crate} has forbidden workspace deps: {sorted(illegal)}")
    if crate == "smi-ir":
        external = deps - workspace_deps
        unapproved = external - SMI_IR_ALLOWED_EXTERNAL
        if unapproved:
            errors.append(f"smi-ir has unapproved foundational dependencies: {sorted(unapproved)}")

patch_debris = sorted(
    path.relative_to(ROOT)
    for pattern in ("*.rej", "*.orig")
    for path in ROOT.rglob(pattern)
    if "target" not in path.parts and ".git" not in path.parts
)
if patch_debris:
    errors.append(
        "patch debris must be resolved before verification: "
        + ", ".join(str(path) for path in patch_debris)
    )


# The AI Builder is orchestration above runtime. Runtime must remain ignorant of agent/catalog/
# transport concepts and continue interpreting CoreProgram only.
runtime_forbidden = (
    "AgentBuilder",
    "BuilderBundle",
    "BuilderRequest",
    "CatalogQuery",
    "ToolsmithRequest",
    "BuildRequest",
)
for source in (ROOT / "crates/smi-runtime/src").glob("*.rs"):
    text = source.read_text(encoding="utf-8")
    leaked = [token for token in runtime_forbidden if token in text]
    if leaked:
        errors.append(
            f"AI Builder symbols leaked into runtime {source.relative_to(ROOT)}: {leaked}"
        )

request_source = (ROOT / "crates/smi-cli/src/wire/request.rs").read_text(encoding="utf-8")
if "module: ModuleRef" in request_source:
    errors.append(
        "AI Builder composition requests must carry exact ModuleKey identity, not ModuleRef"
    )
if "ModuleKey" not in request_source:
    errors.append("AI Builder request protocol no longer exposes exact ModuleKey identity")
if 'tag = "command", rename_all = "snake_case", deny_unknown_fields' not in request_source:
    errors.append("AI Builder command protocol must reject unknown fields")

agent_source = (ROOT / "crates/smi-cli/src/agent.rs").read_text(encoding="utf-8")
if "let mut effects = RejectEffects;" not in agent_source:
    errors.append("AI Builder simulation must retain the RejectEffects authority boundary")
if "EffectHost" in agent_source:
    errors.append("AI Builder surface must not accept a caller-supplied EffectHost")

active = list((ROOT / "docs/plans/active").glob("*.md"))
if len(active) != 1:
    errors.append(f"expected exactly one active plan, found {len(active)}")

required = [
    ROOT / "AGENTS.md",
    ROOT / "ARCHITECTURE.md",
    ROOT / "docs/status/CURRENT.md",
    ROOT / "docs/contracts/SEMANTIC_CORE_R1.md",
    ROOT / "docs/contracts/SYSTEM_IR_R1.md",
    ROOT / "docs/contracts/VERIFIER_RESOLVER_R1.md",
    ROOT / "docs/contracts/CORE_IR_RUNTIME_R1.md",
    ROOT / "docs/contracts/CONSTRUCTION_LIBRARY_R1.md",
    ROOT / "docs/contracts/AI_BUILDER_SURFACE_R1.md",
    ROOT / "docs/agent-workflow/RELEASE_QUALIFICATION.md",
    ROOT / "scripts/pre-submit.sh",
    ROOT / "scripts/pre_submit_static.py",
]
for path in required:
    if not path.is_file():
        errors.append(f"missing required repository authority: {path.relative_to(ROOT)}")

# Shell entrypoints are part of the repository's operational contract. Packaging must preserve
# their executable mode so a freshly extracted candidate can run the documented commands
# without a repair step.
for script in sorted((ROOT / "scripts").glob("*.sh")):
    if not script.stat().st_mode & 0o111:
        errors.append(f"shell entrypoint is not executable: {script.relative_to(ROOT)}")

if errors:
    print("ARCHITECTURE CHECK: FAIL")
    for error in errors:
        print(f"- {error}")
    sys.exit(1)

print("ARCHITECTURE CHECK: PASS")
