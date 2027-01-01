"""Tests for scripts/changelog-draft.sh, which drafts a release section from commit messages."""

import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("changelog-draft.sh")
CO_AUTHOR = "Co-authored-by: Agent <agent@example.com>"
ENV = {
    **{key: value for key, value in os.environ.items() if not key.startswith("GIT_")},
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_AUTHOR_NAME": "Test",
    "GIT_AUTHOR_EMAIL": "test@example.com",
    "GIT_COMMITTER_NAME": "Test",
    "GIT_COMMITTER_EMAIL": "test@example.com",
}


def draft(*messages):
    """Return {section title: [items]} for a repository with these commits after the release tag."""
    with tempfile.TemporaryDirectory() as root:

        def run(*command, text=None):
            return subprocess.run(
                command, cwd=root, env=ENV, input=text, capture_output=True, encoding="utf-8", check=True
            ).stdout

        def commit(message):
            run("git", "commit", "-q", "--allow-empty", "--cleanup=verbatim", "-F", "-", text=message)

        run("git", "init", "-q")
        commit("Release\n\nChangelog: Already released.\n")
        run("git", "tag", "v1.0.0")
        for message in messages:
            commit(message)
        output = run("bash", str(SCRIPT))

    sections = {}
    for line in output.splitlines():
        if line.startswith("### "):
            items = sections.setdefault(line[4:], [])
        elif line.startswith("- "):
            items.append(line[2:])
    return sections


class ChangelogDraftTests(unittest.TestCase):
    def assert_notes(self, message, changes=(), breaking=()):
        expected = {}
        if breaking:
            expected["Breaking"] = list(breaking)
        if changes:
            expected["Changes"] = list(changes)
        self.assertEqual(draft(message), expected)

    def test_trailers_in_the_last_paragraph(self):
        self.assert_notes(f"Fix (#1)\n\nWhy.\n\nChangelog: One.\n{CO_AUTHOR}\n", ["One."])

    def test_squash_moves_the_co_author_to_its_own_paragraph(self):
        for message in (
            f"Fix (#1)\n\nWhy.\n\nChangelog: One.\n\n{CO_AUTHOR}\n",
            f"Fix (#1)\n\nWhy.\n\nChangelog: One.\n\n\nSession: https://example.com/1\n\n{CO_AUTHOR}\n",
        ):
            with self.subTest(message=message):
                self.assert_notes(message, ["One."])

    def test_squash_of_several_commits_keeps_every_note(self):
        self.assert_notes(
            "Feature (#1)\n\n* Add it\n\nWhy.\n\nChangelog: One.\n\n* Extend it\n\n"
            f"Breaking: Rename x.\nChangelog: Two.\n* Tidy up\n\n---------\n\n{CO_AUTHOR}\n",
            ["One.", "Two."],
            ["Rename x."],
        )

    def test_several_notes_in_one_paragraph(self):
        self.assert_notes(
            f"Fix (#1)\n\nChangelog: One.\nChangelog: Two.\nBreaking: Three.\n\n{CO_AUTHOR}\n",
            ["One.", "Two."],
            ["Three."],
        )

    def test_wrapped_note_is_one_item(self):
        for wrap in ("\n  ", "\n"):
            with self.subTest(wrap=wrap):
                self.assert_notes(f"Fix (#1)\n\nChangelog: One{wrap}two.\n{CO_AUTHOR}\n", ["One two."])

    def test_windows_line_ends(self):
        self.assert_notes(f"Fix (#1)\r\n\r\nChangelog: One.\r\n\r\n{CO_AUTHOR}\r\n", ["One."])

    def test_note_text_is_kept_as_written(self):
        note = r"`a::b` and `c: D` use \n, 100% of «x», **Create View...** & é."
        self.assert_notes(f"Fix (#1)\n\nChangelog: {note}\n\n{CO_AUTHOR}\n", [note])

    def test_commit_without_a_note_goes_to_triage(self):
        for body in ("", "\n\nThe Changelog: line is missing.\n", "\n\nChangelog:\n", f"\n\n{CO_AUTHOR}\n"):
            with self.subTest(body=body):
                sections = draft(f"Refactor (#1){body}")
                self.assertEqual(list(sections), ["Other commits (triage)"])
                self.assertRegex(sections["Other commits (triage)"][0], r"^Refactor \(#1\) \([0-9a-f]+\)$")

    def test_oldest_commit_comes_first_and_commits_do_not_mix(self):
        sections = draft("A\n\nChangelog: One.", "B", "C\n\nBreaking: Two.", "D\n\nChangelog: Three.")
        self.assertEqual(sections["Changes"], ["One.", "Three."])
        self.assertEqual(sections["Breaking"], ["Two."])
        self.assertEqual(len(sections["Other commits (triage)"]), 1)


if __name__ == "__main__":
    unittest.main()
