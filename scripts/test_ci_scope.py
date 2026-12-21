"""Tests for scripts/ci-scope.sh, which decides whether CI may skip the code jobs."""

import subprocess
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("ci-scope.sh")


def scope(*paths, end="\n"):
    text = "\n".join(paths) + (end if paths else "")
    result = subprocess.run(["bash", SCRIPT], input=text, capture_output=True, text=True, check=True)
    return result.stdout.strip()


class CiScopeTests(unittest.TestCase):
    def test_prose_and_images_are_docs_only(self):
        self.assertEqual(
            scope(
                "README.md",
                "CHANGELOG.md",
                "vscode/README.md",
                "brand/readme-banner-light.png",
                "vscode/media/marketplace/grid-view-light.png",
                "docs/user/VALIDATION.md",
                "docs/spec-interpretations.md",
            ),
            "docs-only",
        )

    def test_one_other_file_runs_everything(self):
        for path in (
            "crates/server/src/main.rs",
            "examples",
            "Cargo.lock",
            ".github/workflows/ci.yml",
            "vscode/package.json",
            "vscode/media/icons/view.svg",
            "tests/snapshots/README.md",
            "crates/server/templates/init/general/README.md",
        ):
            with self.subTest(path=path):
                self.assertEqual(scope("README.md", path), "full")
                self.assertEqual(scope(path, "README.md"), "full")

    def test_documents_read_by_checks_run_everything(self):
        for path in (
            "docs/generation/ABI.md",
            "docs/generation/generator-abi.json",
            "docs/reference/CONFORMANCE-MATRIX.md",
            "docs/reference/conformance-metadata.json",
            "planning/SYNTAX_FOLLOW_UPS.md",
            "vendor/sysml-v2-parser/docs/conformance-keywords",
        ):
            with self.subTest(path=path):
                self.assertEqual(scope(path), "full")

    def test_no_known_change_runs_everything(self):
        self.assertEqual(scope(), "full")
        self.assertEqual(scope(""), "full")

    def test_last_line_without_newline_counts(self):
        self.assertEqual(scope("README.md", "Cargo.toml", end=""), "full")


if __name__ == "__main__":
    unittest.main()
