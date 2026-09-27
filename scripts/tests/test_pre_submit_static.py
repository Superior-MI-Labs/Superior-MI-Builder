#!/usr/bin/env python3
from __future__ import annotations

import importlib.util
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "pre_submit_static.py"
SPEC = importlib.util.spec_from_file_location("pre_submit_static", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
MODULE = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MODULE
SPEC.loader.exec_module(MODULE)


class PreSubmitStaticTests(unittest.TestCase):
    def write_rust(self, source: str) -> Path:
        temp = tempfile.NamedTemporaryFile("w", suffix=".rs", delete=False)
        with temp:
            temp.write(source)
        self.addCleanup(Path(temp.name).unlink, missing_ok=True)
        return Path(temp.name)

    def test_function_scanner_ignores_braces_in_strings_and_comments(self) -> None:
        path = self.write_rust(
            'fn small() {\n'
            '    let text = "{ not a block }";\n'
            '    // } not a block\n'
            '    if true {\n'
            '        let _ = text;\n'
            '    }\n'
            '}\n'
        )
        spans = MODULE.function_spans(path)
        self.assertEqual([(span.name, span.start_line, span.end_line) for span in spans], [("small", 1, 7)])

    def test_oversized_function_crosses_static_release_guard(self) -> None:
        body = "".join(f"    let value_{index} = {index};\n" for index in range(100))
        path = self.write_rust(f"fn giant() {{\n{body}}}\n")
        span = MODULE.function_spans(path)[0]
        code_lines = MODULE.strip_rust_noncode(path.read_text(encoding="utf-8")).splitlines()
        self.assertGreater(
            MODULE.substantive_lines(code_lines, span),
            MODULE.MAX_FUNCTION_SUBSTANTIVE_LINES,
        )

    def test_split_functions_stay_below_static_release_guard(self) -> None:
        left = "".join(f"    let left_{index} = {index};\n" for index in range(40))
        right = "".join(f"    let right_{index} = {index};\n" for index in range(40))
        path = self.write_rust(f"fn left() {{\n{left}}}\n\nfn right() {{\n{right}}}\n")
        code_lines = MODULE.strip_rust_noncode(path.read_text(encoding="utf-8")).splitlines()
        for span in MODULE.function_spans(path):
            self.assertLessEqual(
                MODULE.substantive_lines(code_lines, span),
                MODULE.MAX_FUNCTION_SUBSTANTIVE_LINES,
            )

    def test_builder_request_helper_must_borrow_transport_document(self) -> None:
        bad = self.write_rust(
            "fn wire_request(request: BuilderRequestDocument) {\n"
            "    let _ = serde_json::to_vec(&request);\n"
            "}\n"
        )
        good = self.write_rust(
            "fn wire_request(request: &BuilderRequestDocument) {\n"
            "    let _ = serde_json::to_vec(request);\n"
            "}\n"
        )
        self.assertIsNotNone(
            MODULE.BUILDER_REQUEST_BY_VALUE_PATTERN.search(bad.read_text(encoding="utf-8"))
        )
        self.assertIsNone(
            MODULE.BUILDER_REQUEST_BY_VALUE_PATTERN.search(good.read_text(encoding="utf-8"))
        )


if __name__ == "__main__":
    unittest.main()
