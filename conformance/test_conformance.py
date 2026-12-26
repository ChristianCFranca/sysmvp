"""Tests for the ratchet's comparison rules. No network, no Spec42 binary."""
import unittest

import conformance


def finding(code, kind="OWN", file="A.sysml", line=1):
    return {"kind": kind, "file": file, "line": line, "code": code, "message": ""}


def diagnostic(code, file="training/A.sysml", line=1, severity="error"):
    return {"file": file, "line": line, "severity": severity, "code": code, "message": ""}


def report(divergences=(), own=(), spec=(), folders=()):
    return {"divergences": list(divergences), "own_findings": list(own), "spec_findings": list(spec),
            "folder_differences": list(folders)}


class CheckSuite(unittest.TestCase):
    def test_equal_findings_match(self):
        same = report([finding("a", "FN")], [finding("b")], [finding("c", "SPEC")])
        self.assertEqual(conformance.check_suite("s", same, same), [])

    def test_every_list_must_match_the_baseline(self):
        for field in ("divergences", "own_findings", "spec_findings"):
            with self.subTest(field=field):
                empty, one = report(), report()
                one[field] = [finding("a")]
                self.assertIn("1 new", conformance.check_suite("s", empty, one)[0])
                self.assertIn("no longer reported", conformance.check_suite("s", one, empty)[0])

    def test_a_removal_does_not_hide_an_addition(self):
        problems = conformance.check_suite("s", report(own=[finding("old")]), report(own=[finding("new")]))
        self.assertEqual(len(problems), 2)

    def test_repeated_findings_are_counted(self):
        once, twice = report(own=[finding("a")]), report(own=[finding("a"), finding("a")])
        self.assertIn("1 new", conformance.check_suite("s", once, twice)[0])

    def test_a_finding_that_depends_on_the_open_models_fails(self):
        differences = conformance.folder_differences([], [diagnostic("unresolved_reference")])
        problems = conformance.check_suite("s", report(), report(folders=differences))
        self.assertIn("only in the folder alone: training/A.sysml:1  error unresolved_reference", problems[0])


class FolderDifferences(unittest.TestCase):
    def test_order_and_message_do_not_matter(self):
        a, b = diagnostic("a"), diagnostic("b")
        self.assertEqual(conformance.folder_differences([a, b], [{**b, "message": "other"}, a]), [])

    def test_both_directions_are_reported(self):
        differences = conformance.folder_differences([diagnostic("a")], [diagnostic("b")])
        self.assertEqual([(d["code"], d["only"]) for d in differences],
                         [("a", "whole workspace"), ("b", "folder alone")])


if __name__ == "__main__":
    unittest.main()
