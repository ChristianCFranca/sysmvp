#!/usr/bin/env bash
# Draft the CHANGELOG.md section for the next release from the commits since the last release.
#
# Commits carry their user-visible note on lines of their own (see AGENTS.md):
#   Changelog: <one user-facing sentence>
#   Breaking:  <what a consumer must change>
# This prints the Breaking and Changelog notes, then the subjects of the remaining commits for
# triage. Release preparation edits the result into the `## [x.y.z]` section; feature and fix
# changes never edit CHANGELOG.md.
#
# The notes are read anywhere in the message body, not with git's trailer parser: git only looks at
# the last paragraph, and GitHub's squash merge moves `Co-authored-by:` into a paragraph of its own
# and leaves the notes of each squashed commit in the middle of the message.
#
# Usage: scripts/changelog-draft.sh [<since-ref>]   (default: the latest v* tag)
set -euo pipefail

since="${1:-$(git describe --tags --abbrev=0 --match 'v[0-9]*')}"
range="${since}..HEAD"

# Print the notes of one kind (`Changelog` or `Breaking`) as list items, oldest commit first. With
# `other`, print the subjects of the commits that carry neither, so nothing user-visible is missed.
# A note runs to the next blank line, `Token:` line or squashed-commit title (`* <subject>`).
draft_items() {
  git log --no-merges --reverse --format='%x1e%s (%h)%n%b' "$range" |
    awk -v want="$1" '
      function end_note() {
        if (kind != "" && note != "") {
          noted = 1
          if (kind == tolower(want)) print "- " note
        }
        kind = ""; note = ""
      }
      function end_commit() {
        end_note()
        if (want == "other" && title != "" && !noted) print "- " title
      }
      { sub(/\r$/, "") }
      /^\036/ { end_commit(); title = substr($0, 2); noted = 0; next }
      /^[[:space:]]*$/ || /^\* / { end_note(); next }
      /^[A-Za-z][A-Za-z0-9-]*:/ {
        end_note()
        token = tolower(substr($0, 1, index($0, ":") - 1))
        if (token != "changelog" && token != "breaking") next
        kind = token
        $0 = substr($0, index($0, ":") + 1)
      }
      kind != "" {
        gsub(/^[[:space:]]+|[[:space:]]+$/, "")
        if ($0 != "") note = (note == "" ? $0 : note " " $0)
      }
      END { end_commit() }
    '
}

print_section() {
  local title="$1" items="$2"
  if [ -n "$items" ]; then
    printf '### %s\n\n%s\n\n' "$title" "$items"
  fi
}

printf '<!-- Draft from %s; edit into the release section of CHANGELOG.md. -->\n\n' "$range"
print_section "Breaking" "$(draft_items Breaking)"
print_section "Changes" "$(draft_items Changelog)"
print_section "Other commits (triage)" "$(draft_items other)"
