//! Lexer-based tokenization for semantic highlighting fallback (when parse fails).

use crate::types::*;
use sysml_query::syntax::is_reserved_keyword;

/// Reserved keywords that name a relationship between elements rather than declare one.
///
/// Every entry is a SysML reserved keyword (the test at the end of this file pins that), so classifying by
/// spelling is exact: a reserved word can only ever be that keyword.
pub(crate) const RELATIONSHIP_KEYWORDS: &[&str] = &[
    "allocate",
    "bind",
    "connect",
    "crosses",
    "defined",
    "dependency",
    "exhibit",
    "expose",
    "frame",
    "include",
    "perform",
    "redefines",
    "references",
    "satisfy",
    "specializes",
    "subsets",
    "verify",
];

fn is_relationship_keyword(word: &str) -> bool {
    RELATIONSHIP_KEYWORDS.binary_search(&word).is_ok()
}

/// Whether the `<` at `open` starts a short name: `<`, one name, `>` (SysML 8.2.2.2, Identification).
///
/// No operand is checked before the `<`: `a < b > c` compares a Boolean, so it is never a valid
/// expression.
fn opens_short_name(chars: &[char], open: usize) -> bool {
    let skip_spaces = |mut i: usize| {
        while chars.get(i).is_some_and(|c| c.is_whitespace()) {
            i += 1;
        }
        i
    };
    let start = skip_spaces(open + 1);
    let mut i = start;
    if chars.get(i) == Some(&'\'') {
        i += 1;
        while chars.get(i).is_some_and(|c| *c != '\'') {
            i += if chars[i] == '\\' { 2 } else { 1 };
        }
        i += 1;
    } else {
        while chars
            .get(i)
            .is_some_and(|c| c.is_alphanumeric() || *c == '_')
        {
            i += 1;
        }
    }
    i > start && chars.get(skip_spaces(i)) == Some(&'>')
}

/// Token: (line, start_char, length, type_index).
/// Returns (tokens, still_inside_block_comment).
pub fn tokenize_line(
    line: &str,
    line_index: u32,
    in_block_comment: bool,
) -> (Vec<(u32, u32, u32, u32)>, bool) {
    let mut tokens = Vec::new();
    let mut i = 0;
    let chars: Vec<char> = line.chars().collect();
    let n = chars.len();
    let mut still_in_block_comment = in_block_comment;
    let mut already_continued_block = false;
    let mut last_was_colon = false;
    let mut expect_package_name = false;
    let mut expect_import_name = false;

    while i < n {
        if !already_continued_block && (in_block_comment || still_in_block_comment) {
            already_continued_block = true;
            let start = i;
            while i + 1 < n {
                if chars[i] == '*' && chars[i + 1] == '/' {
                    i += 2;
                    still_in_block_comment = false;
                    tokens.push((line_index, start as u32, (i - start) as u32, TYPE_COMMENT));
                    break;
                }
                i += 1;
            }
            if still_in_block_comment {
                tokens.push((line_index, start as u32, (n - start) as u32, TYPE_COMMENT));
                i = n;
            }
            continue;
        }

        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }

        if i + 1 < n
            && chars[i] == '/'
            && chars[i + 1] == '/'
            && (i + 2 >= n || chars[i + 2] != '*')
        {
            let start = i;
            while i < n {
                i += 1;
            }
            last_was_colon = false;
            tokens.push((line_index, start as u32, (i - start) as u32, TYPE_COMMENT));
            continue;
        }

        if chars[i] == '/' && i + 1 < n {
            if chars[i + 1] == '*' {
                let start = i;
                i += 2;
                let mut found_closing = false;
                while i + 1 < n {
                    if chars[i] == '*' && chars[i + 1] == '/' {
                        i += 2;
                        found_closing = true;
                        break;
                    }
                    i += 1;
                }
                if !found_closing {
                    // The comment runs to the end of the line, last character included.
                    i = n;
                    still_in_block_comment = true;
                }
                last_was_colon = false;
                tokens.push((line_index, start as u32, (i - start) as u32, TYPE_COMMENT));
                continue;
            }
            if i + 2 < n && chars[i + 1] == '/' && chars[i + 2] == '*' {
                let start = i;
                i += 3;
                let mut found_closing = false;
                while i + 1 < n {
                    if chars[i] == '*' && chars[i + 1] == '/' {
                        i += 2;
                        found_closing = true;
                        break;
                    }
                    i += 1;
                }
                if !found_closing {
                    // The comment runs to the end of the line, last character included.
                    i = n;
                    still_in_block_comment = true;
                }
                last_was_colon = false;
                tokens.push((line_index, start as u32, (i - start) as u32, TYPE_COMMENT));
                continue;
            }
        }

        if chars[i] == '\'' {
            let start = i;
            i += 1;
            while i < n && chars[i] != '\'' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            if i < n {
                i += 1;
            }
            last_was_colon = false;
            tokens.push((line_index, start as u32, (i - start) as u32, TYPE_STRING));
            continue;
        }

        if chars[i] == '"' {
            let start = i;
            i += 1;
            while i < n && chars[i] != '"' {
                if chars[i] == '\\' {
                    i += 1;
                }
                i += 1;
            }
            if i < n {
                i += 1;
            }
            last_was_colon = false;
            tokens.push((line_index, start as u32, (i - start) as u32, TYPE_STRING));
            continue;
        }

        if chars[i] == '@' || chars[i] == '#' {
            let start = i;
            i += 1;
            while i < n
                && (chars[i].is_alphanumeric()
                    || chars[i] == '_'
                    || (chars[i] == ':' && i + 1 < n && chars[i + 1] == ':'))
            {
                if chars[i] == ':' && i + 1 < n && chars[i + 1] == ':' {
                    i += 2;
                } else {
                    i += 1;
                }
            }
            last_was_colon = false;
            // `@` and `#` introduce nothing but metadata in SysML: `@M` annotates, `#M` is
            // prefix metadata. A lone `#` (no name after it) stays an operator.
            let token_type = if i - start > 1 {
                TYPE_METADATA
            } else {
                TYPE_OPERATOR
            };
            tokens.push((line_index, start as u32, (i - start) as u32, token_type));
            continue;
        }

        if chars[i] == ':' && i + 2 < n && chars[i + 1] == ':' && chars[i + 2] == '>' {
            last_was_colon = false;
            tokens.push((line_index, i as u32, 3, TYPE_RELATIONSHIP));
            i += 3;
            continue;
        }
        if chars[i] == ':' && i + 1 < n && chars[i + 1] == '>' {
            let start = i;
            i += 2;
            if i < n && chars[i] == '>' {
                i += 1;
            }
            last_was_colon = false;
            tokens.push((
                line_index,
                start as u32,
                (i - start) as u32,
                TYPE_RELATIONSHIP,
            ));
            continue;
        }
        if chars[i] == ':' && i + 1 < n && chars[i + 1] == ':' {
            last_was_colon = false;
            tokens.push((line_index, i as u32, 2, TYPE_OPERATOR));
            i += 2;
            continue;
        }
        if chars[i] == '.' && i + 1 < n && chars[i + 1] == '.' {
            last_was_colon = false;
            tokens.push((line_index, i as u32, 2, TYPE_OPERATOR));
            i += 2;
            continue;
        }
        if chars[i] == '-' && i + 1 < n && chars[i + 1] == '>' {
            last_was_colon = false;
            tokens.push((line_index, i as u32, 2, TYPE_OPERATOR));
            i += 2;
            continue;
        }

        if chars[i].is_ascii_digit()
            || (chars[i] == '-' && i + 1 < n && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            if chars[i] == '-' {
                i += 1;
            }
            while i < n && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i < n && chars[i] == '.' && i + 1 < n && chars[i + 1].is_ascii_digit() {
                i += 1;
                while i < n && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if i < n && (chars[i] == 'e' || chars[i] == 'E') {
                i += 1;
                if i < n && (chars[i] == '+' || chars[i] == '-') {
                    i += 1;
                }
                while i < n && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            last_was_colon = false;
            tokens.push((line_index, start as u32, (i - start) as u32, TYPE_NUMBER));
            continue;
        }

        if chars[i].is_alphabetic() || chars[i] == '_' {
            let start = i;
            while i < n && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '-') {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            let len = (i - start) as u32;
            let token_type = if is_relationship_keyword(&word) {
                last_was_colon = false;
                expect_import_name = false;
                expect_package_name = false;
                TYPE_RELATIONSHIP
            } else if is_reserved_keyword(&word) {
                last_was_colon = false;
                if word == "package" {
                    expect_package_name = true;
                    expect_import_name = false;
                } else if word == "import" {
                    expect_import_name = true;
                    expect_package_name = false;
                } else {
                    expect_import_name = false;
                    expect_package_name = false;
                }
                TYPE_KEYWORD
            } else if expect_package_name {
                expect_package_name = false;
                expect_import_name = false;
                TYPE_NAMESPACE
            } else if expect_import_name {
                expect_import_name = false;
                TYPE_NAMESPACE
            } else if last_was_colon {
                last_was_colon = false;
                TYPE_TYPE
            } else {
                TYPE_VARIABLE
            };
            tokens.push((line_index, start as u32, len, token_type));
            continue;
        }

        if chars[i] == ';'
            || chars[i] == ','
            || chars[i] == '('
            || chars[i] == ')'
            || chars[i] == '{'
            || chars[i] == '}'
            || chars[i] == '['
            || chars[i] == ']'
            || chars[i] == '='
            || chars[i] == '.'
            || chars[i] == ':'
            || chars[i] == '>'
            || chars[i] == '-'
            || (chars[i] == '<' && opens_short_name(&chars, i))
        {
            let start = i;
            last_was_colon = chars[i] == ':';
            // A lone `:` is feature typing (`defined by` / `typed by`); `:=` is assignment.
            let token_type = if chars[i] == ':' && (i + 1 >= n || chars[i + 1] != '=') {
                TYPE_RELATIONSHIP
            } else {
                TYPE_OPERATOR
            };
            i += 1;
            tokens.push((line_index, start as u32, (i - start) as u32, token_type));
            continue;
        }

        i += 1;
    }

    (tokens, still_in_block_comment)
}

#[cfg(test)]
mod relationship_keyword_tests {
    use super::*;

    #[test]
    fn relationship_keywords_are_sorted_reserved_keywords() {
        assert!(RELATIONSHIP_KEYWORDS
            .windows(2)
            .all(|pair| pair[0] < pair[1]));
        for keyword in RELATIONSHIP_KEYWORDS {
            assert!(is_reserved_keyword(keyword), "{keyword} is not reserved");
        }
    }
}
