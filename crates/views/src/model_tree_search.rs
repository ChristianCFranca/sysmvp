//! The search of the model tree: the elements a few words describe, over every open project.

use std::collections::HashMap;

use sysml_query::resolved_slice::{MembershipRole, PublishedModel, SymbolId, TreeElement};

use crate::model_tree::{content, path_rows, reading, Reading};
use crate::model_tree_wire::{ModelTreeSearchParams, ModelTreeSearchResult};

/// The language-server request that answers [`ModelTreeSearchParams`].
pub const MODEL_TREE_SEARCH_METHOD: &str = "sysmvp/modelTreeSearch";

/// More than a reader goes through before they write another word.
const MAX_MATCHES: usize = 100;
/// A shorter word is the start of too many kinds to mean one.
const MIN_KIND_WORD: usize = 3;

/// How well an element matches, the best first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Rank {
    IsName,
    StartsName,
    /// The row has every word.
    Reads,
    /// Its kind or its owners have some of the words.
    Describes,
}

/// What an author asks for.
struct Query {
    /// The words as one name, which may have spaces.
    name: String,
    words: Vec<String>,
}

impl Query {
    fn new(text: &str) -> Self {
        let words: Vec<_> = text
            .replace("::", " ")
            .split_whitespace()
            // `<'R-1'>` as the source writes it.
            .map(|word| word.trim_matches(['\'', '<', '>']).to_lowercase())
            .filter(|word| !word.is_empty())
            .collect();
        Self {
            name: words.join(" "),
            words,
        }
    }

    fn rank(&self, element: &TreeElement, read: &Reading, owners: &[TreeElement]) -> Option<Rank> {
        let names = [Some(&read.label), read.short_name.as_ref()]
            .map(|name| name.map(|n| n.to_lowercase()));
        let detail = read.detail.as_ref().map(|detail| detail.to_lowercase());
        let reads = |word: &String| {
            names
                .iter()
                .chain([&detail])
                .flatten()
                .any(|t| t.contains(word))
        };
        if self.words.iter().all(reads) {
            let has =
                |is: fn(&str, &str) -> bool| names.iter().flatten().any(|n| is(n, &self.name));
            return Some(if has(|name, query| name == query) {
                Rank::IsName
            } else if has(|name, query| name.starts_with(query)) {
                Rank::StartsName
            } else {
                Rank::Reads
            });
        }
        let kinds = kind_words(element);
        let is = |word: &String| {
            reads(word)
                || word.chars().count() >= MIN_KIND_WORD
                    && kinds.iter().any(|kind| kind.starts_with(word))
        };
        let owned = |word: &String| {
            let names = owners
                .iter()
                .flat_map(|owner| [&owner.name, &owner.short_name]);
            names
                .flatten()
                .any(|name| name.to_lowercase().contains(word))
        };
        (self.words.iter().any(is) && self.words.iter().all(|word| is(word) || owned(word)))
            .then_some(Rank::Describes)
    }
}

/// `part definition` of a `PartDefinition`, with its role where the source writes that.
fn kind_words(element: &TreeElement) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for letter in element.kind.as_str().chars() {
        if letter.is_uppercase() || words.is_empty() {
            words.push(String::new());
        }
        if let Some(word) = words.last_mut() {
            word.extend(letter.to_lowercase());
        }
    }
    let keyword = element.role.filter(|role| {
        use MembershipRole as R;
        matches!(
            role,
            R::Subject
                | R::Actor
                | R::Stakeholder
                | R::Objective
                | R::Variant
                | R::StateSubaction(_)
        )
    });
    words.extend(keyword.map(|role| role.as_str().to_owned()));
    if element.is_message {
        words.push("message".to_owned());
    }
    words
}

/// What `params` describes in the projects, each named by its root.
pub fn model_tree_search(
    projects: &[(&str, &PublishedModel)],
    params: &ModelTreeSearchParams,
) -> ModelTreeSearchResult {
    let query = Query::new(&params.query);
    let content = content(params.everything);
    let mut found: Vec<(bool, Rank, usize, SymbolId)> = Vec::new();
    if !query.words.is_empty() {
        // Every project that uses a library reads the same file, and the first one speaks for it.
        let mut libraries = HashMap::new();
        for (index, (_, model)) in projects.iter().enumerate() {
            let tree = model.tree();
            for is_library in [false, true] {
                let mut statements = tree.statements();
                tree.visit(is_library, content, |path| {
                    let Some((element, owners)) = path.split_last() else {
                        return;
                    };
                    let read = reading(element, &mut statements);
                    let Some(rank) = query.rank(element, &read, owners) else {
                        return;
                    };
                    let is_new = !is_library || projects.len() == 1 || {
                        let file = model.document_identity(element.location.document);
                        *libraries.entry(file).or_insert(index) == index
                    };
                    if is_new {
                        found.push((is_library, rank, index, element.identity));
                    }
                });
            }
        }
    }
    let total = u32::try_from(found.len()).unwrap_or(u32::MAX);
    // The sort keeps the source order of equals.
    found.sort_by_key(|(is_library, rank, _, _)| (*is_library, *rank));
    let matches = found
        .into_iter()
        .take(MAX_MATCHES)
        .filter_map(|(_, _, index, symbol)| {
            let (root, model) = projects[index];
            let path = model.tree().path_to(symbol, content)?;
            Some(path_rows(model, root.to_owned(), &path))
        })
        .collect();
    ModelTreeSearchResult { matches, total }
}
