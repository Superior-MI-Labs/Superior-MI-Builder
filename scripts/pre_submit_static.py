#!/usr/bin/env python3
"""Fast release preflight that does not require a Rust toolchain.

This is deliberately conservative. It catches repository-state and source-shape regressions that
have repeatedly escaped generation environments before the authoritative Cargo/Clippy gate runs.
It does not replace rustc, Clippy, or tests.
"""

from __future__ import annotations

import re
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MAX_FUNCTION_SUBSTANTIVE_LINES = 90  # Early-warning headroom before Clippy's too_many_lines gate.
BUILDER_REQUEST_BY_VALUE_PATTERN = re.compile(
    r"\bfn\s+[A-Za-z_][A-Za-z0-9_]*\s*\([^)]*\brequest\s*:\s*BuilderRequestDocument\b",
    re.DOTALL,
)

ALLOWED_CLIPPY_SUPPRESSIONS = {
    ("crates/smi-compiler/tests/verifier.rs", "too_many_arguments"),
    ("crates/smi-ir/src/module_manifest.rs", "too_many_arguments"),
    ("crates/smi-ir/src/core_ir/program.rs", "too_many_arguments"),
}


@dataclass(frozen=True)
class FunctionSpan:
    name: str
    start_line: int
    end_line: int

    @property
    def physical_lines(self) -> int:
        return self.end_line - self.start_line + 1


def rust_sources() -> list[Path]:
    return sorted(
        path
        for path in ROOT.rglob("*.rs")
        if ".git" not in path.parts and "target" not in path.parts
    )


def strip_rust_noncode(text: str) -> str:
    """Replace comments and string/char contents with spaces while preserving newlines/braces."""
    out: list[str] = []
    i = 0
    block_depth = 0
    mode = "code"
    raw_hashes = 0

    while i < len(text):
        ch = text[i]
        nxt = text[i + 1] if i + 1 < len(text) else ""

        if mode == "line_comment":
            if ch == "\n":
                out.append("\n")
                mode = "code"
            else:
                out.append(" ")
            i += 1
            continue

        if mode == "block_comment":
            if ch == "/" and nxt == "*":
                block_depth += 1
                out.extend((" ", " "))
                i += 2
            elif ch == "*" and nxt == "/":
                block_depth -= 1
                out.extend((" ", " "))
                i += 2
                if block_depth == 0:
                    mode = "code"
            else:
                out.append("\n" if ch == "\n" else " ")
                i += 1
            continue

        if mode == "string":
            if ch == "\\":
                out.append(" ")
                if i + 1 < len(text):
                    out.append("\n" if text[i + 1] == "\n" else " ")
                i += 2
            elif ch == '"':
                out.append(" ")
                i += 1
                mode = "code"
            else:
                out.append("\n" if ch == "\n" else " ")
                i += 1
            continue

        if mode == "raw_string":
            closing = '"' + ('#' * raw_hashes)
            if text.startswith(closing, i):
                out.extend(" " * len(closing))
                i += len(closing)
                mode = "code"
            else:
                out.append("\n" if ch == "\n" else " ")
                i += 1
            continue

        if mode == "char":
            if ch == "\\":
                out.append(" ")
                if i + 1 < len(text):
                    out.append(" ")
                i += 2
            elif ch == "'":
                out.append(" ")
                i += 1
                mode = "code"
            else:
                out.append("\n" if ch == "\n" else " ")
                i += 1
            continue

        # code mode
        if ch == "/" and nxt == "/":
            out.extend((" ", " "))
            i += 2
            mode = "line_comment"
            continue
        if ch == "/" and nxt == "*":
            out.extend((" ", " "))
            i += 2
            mode = "block_comment"
            block_depth = 1
            continue
        if ch == '"':
            out.append(" ")
            i += 1
            mode = "string"
            continue

        # raw strings: r"...", r#"..."#, br#"..."#
        raw_match = re.match(r"(?:b)?r(#+)?\"", text[i:])
        if raw_match:
            token = raw_match.group(0)
            raw_hashes = len(raw_match.group(1) or "")
            out.extend(" " * len(token))
            i += len(token)
            mode = "raw_string"
            continue

        # A lifetime starts with apostrophe too. Treat as char only when a closing apostrophe is
        # visible very soon; otherwise preserve it as code.
        if ch == "'":
            closing = text.find("'", i + 1, min(len(text), i + 6))
            if closing != -1:
                out.append(" ")
                i += 1
                mode = "char"
                continue

        out.append(ch)
        i += 1

    return "".join(out)


def function_spans(path: Path) -> list[FunctionSpan]:
    text = path.read_text(encoding="utf-8")
    code = strip_rust_noncode(text)
    starts = [0]
    starts.extend(match.end() for match in re.finditer("\n", code))

    def line_for_offset(offset: int) -> int:
        # Source files are small enough that a binary search is unnecessary here.
        lo, hi = 0, len(starts)
        while lo + 1 < hi:
            mid = (lo + hi) // 2
            if starts[mid] <= offset:
                lo = mid
            else:
                hi = mid
        return lo + 1

    pattern = re.compile(
        r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*(?:<[^;{]*?>\s*)?\([^;{]*?\)"
        r"(?:\s*->\s*[^;{]+)?\s*(?:where\s+[^;{]+)?\s*\{",
        re.MULTILINE | re.DOTALL,
    )
    spans: list[FunctionSpan] = []
    for match in pattern.finditer(code):
        open_brace = code.find("{", match.start(), match.end())
        if open_brace == -1:
            continue
        depth = 0
        end = None
        for index in range(open_brace, len(code)):
            if code[index] == "{":
                depth += 1
            elif code[index] == "}":
                depth -= 1
                if depth == 0:
                    end = index
                    break
        if end is None:
            continue
        spans.append(
            FunctionSpan(
                name=match.group(1),
                start_line=line_for_offset(match.start()),
                end_line=line_for_offset(end),
            )
        )
    return spans


def substantive_lines(code_lines: list[str], span: FunctionSpan) -> int:
    count = 0
    for line in code_lines[span.start_line - 1 : span.end_line]:
        token = line.strip()
        if not token:
            continue
        if re.fullmatch(r"[{}()\[\],;]+", token):
            continue
        if token.startswith("#["):
            continue
        count += 1
    return count


def check_toolchain(errors: list[str]) -> None:
    toolchain = ROOT / "rust-toolchain.toml"
    if not toolchain.is_file():
        errors.append("rust-toolchain.toml is missing")
        return
    with toolchain.open("rb") as handle:
        data = tomllib.load(handle)
    channel = str(data.get("toolchain", {}).get("channel", ""))
    if not re.fullmatch(r"\d+\.\d+\.\d+", channel):
        errors.append(
            f"rust-toolchain.toml must pin an exact release, found channel={channel!r}"
        )


def check_repository_debris(errors: list[str]) -> None:
    patch_debris = sorted(
        path.relative_to(ROOT)
        for pattern in ("*.rej", "*.orig")
        for path in ROOT.rglob(pattern)
        if ".git" not in path.parts and "target" not in path.parts
    )
    if patch_debris:
        errors.append("patch debris exists: " + ", ".join(map(str, patch_debris)))

    generated_debris = sorted(
        path.relative_to(ROOT)
        for path in ROOT.rglob("*")
        if (path.name == "__pycache__" or path.suffix == ".pyc")
        and ".git" not in path.parts
        and "target" not in path.parts
    )
    if generated_debris:
        errors.append(
            "generated Python cache debris exists: "
            + ", ".join(map(str, generated_debris))
        )


def check_rust_sources(errors: list[str]) -> None:
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    edition = str(workspace.get("workspace", {}).get("package", {}).get("edition", ""))

    for path in rust_sources():
        rel = str(path.relative_to(ROOT))
        text = path.read_text(encoding="utf-8")

        if edition == "2021":
            for match in re.finditer(r"(?:&&|\|\|)\s*let\s+", text):
                line = text.count("\n", 0, match.start()) + 1
                errors.append(f"{rel}:{line}: Rust-2024 let-chain syntax in 2021 workspace")

        code_lines = strip_rust_noncode(text).splitlines()
        for span in function_spans(path):
            substantive = substantive_lines(code_lines, span)
            if substantive > MAX_FUNCTION_SUBSTANTIVE_LINES:
                errors.append(
                    f"{rel}:{span.start_line}: function {span.name} has about {substantive} "
                    "substantive source lines; split before the authoritative Clippy gate"
                )

        for match in re.finditer(r"#\[(?:allow|expect)\(clippy::([A-Za-z0-9_]+)\)\]", text):
            lint = match.group(1)
            if (rel, lint) not in ALLOWED_CLIPPY_SUPPRESSIONS:
                line = text.count("\n", 0, match.start()) + 1
                errors.append(f"{rel}:{line}: unapproved Clippy suppression for {lint}")

        for match in re.finditer(r"\|([A-Za-z_][A-Za-z0-9_]*)\|\s*\1\.to_string\(\)", text):
            line = text.count("\n", 0, match.start()) + 1
            errors.append(f"{rel}:{line}: redundant to_string closure candidate")

        # Agent-wire request documents are immutable transport inputs. Test/support helpers should
        # borrow them rather than claim ownership unless a future API deliberately consumes them.
        for match in BUILDER_REQUEST_BY_VALUE_PATTERN.finditer(text):
            line = text.count("\n", 0, match.start()) + 1
            errors.append(
                f"{rel}:{line}: BuilderRequestDocument helper input is passed by value; "
                "borrow the request unless ownership is intentionally consumed"
            )

        must_use_iter = re.compile(
            r"#\[must_use\]\s*(?:pub(?:\([^)]*\))?\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"
            r"[^\{;]*->\s*impl\s+Iterator",
            re.DOTALL,
        )
        for match in must_use_iter.finditer(text):
            line = text.count("\n", 0, match.start()) + 1
            errors.append(
                f"{rel}:{line}: redundant #[must_use] candidate on Iterator-returning "
                f"function {match.group(1)}"
            )


def main() -> int:
    errors: list[str] = []
    check_toolchain(errors)
    check_repository_debris(errors)
    check_rust_sources(errors)

    if errors:
        print("PRE-SUBMIT STATIC: FAIL")
        for error in errors:
            print(f"- {error}")
        return 1

    print("PRE-SUBMIT STATIC: PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
