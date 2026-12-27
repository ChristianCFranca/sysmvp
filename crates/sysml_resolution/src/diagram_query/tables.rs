//! The cells of the columns that the rendering of a table declares. SysML 9.2.19.2.1:
//! `asElementTable` has "columns rendered by applying the columnViews in order to the Element in
//! each row". The library gives no construct that says how (7.26.4), so what a column view shows
//! of the element is decided here; see docs/spec-interpretations.md.

use std::collections::{BTreeMap, BTreeSet};

use super::resolved_values;
use crate::{
    ElementKind, EvaluatedScalar, EvaluationState, MetadataAnnotationValue, PublishedResolution,
    QueryAnswer, RelationshipTarget, SymbolEntry, SymbolId,
};

/// One cell of a declared column.
pub(super) struct ColumnCell {
    pub(super) text: Option<Box<str>>,
    /// The feature of the row's element the cell shows, when it shows only one.
    pub(super) feature: Option<SymbolId>,
}

impl PublishedResolution {
    /// The cell of a column that exposes features: what each of them is in the row's element,
    /// which has the feature itself or one that redefines it. A feature of a metadata definition
    /// (`ModelingMetadata::Rationale::text`) is redefined in the body of each annotation by that
    /// definition (7.27.2), so it is read in the annotations of the element.
    ///
    /// The column names the feature, so the cell gives its value alone, unless the column
    /// exposes features of different names.
    pub(super) fn exposing_column_cell(
        &self,
        row: SymbolId,
        members: &BTreeSet<SymbolId>,
        exposed: &BTreeSet<SymbolId>,
        entries: &BTreeMap<SymbolId, SymbolEntry>,
    ) -> ColumnCell {
        let named = exposed
            .iter()
            .map(|feature| self.feature_name(*feature))
            .collect::<BTreeSet<_>>()
            .len()
            > 1;
        let mut shown = members
            .iter()
            .filter_map(|member| Some((*member, self.exposed_as(*member, exposed)?)))
            .collect::<Vec<_>>();
        // Every row lists the features in the order the model declares the exposed ones.
        shown.sort_by(
            |(_, left), (_, right)| match (entries.get(left), entries.get(right)) {
                (Some(left), Some(right)) => {
                    self.model.location_order(&left.location, &right.location)
                }
                _ => left.cmp(right),
            },
        );
        let features = shown.iter().filter_map(|(member, exposed)| {
            if named {
                return self.named_value(row, *member);
            }
            let is_value = entries
                .get(exposed)
                .is_some_and(|entry| entry.kind.conforms_to(ElementKind::AttributeUsage));
            match self.feature_text(row, *member) {
                Some(value) => Some(value.read()),
                // An attribute without a value is an empty cell; any other feature is there.
                None if is_value => None,
                None => self.feature_name(*member).map(str::to_owned),
            }
        });
        let features = features.collect::<Vec<_>>().join(", ");
        let annotations = resolved_values(self.metadata_annotations(row));
        let annotations = annotations.iter().filter_map(|annotation| {
            let mut values = Vec::new();
            self.exposed_annotation_values(&annotation.body, "", exposed, &mut values);
            match values.as_slice() {
                [] => None,
                [(_, value)] if !named => Some(value.read()),
                values => Some(written_values(values)),
            }
        });
        let text = (!features.is_empty())
            .then_some(features)
            .into_iter()
            .chain(annotations)
            .collect::<Vec<_>>()
            .join("\n");
        ColumnCell {
            text: (!text.is_empty()).then(|| text.into()),
            feature: match shown.as_slice() {
                [(member, _)] => Some(*member),
                _ => None,
            },
        }
    }

    /// The cell of a column without an expose, whose filters select among the members of the
    /// row's element: each of `selected` by name, with its value.
    pub(super) fn filtering_column_cell(&self, row: SymbolId, selected: &[SymbolId]) -> ColumnCell {
        let text = selected
            .iter()
            .filter_map(|member| self.named_value(row, *member))
            .collect::<Vec<_>>()
            .join(", ");
        ColumnCell {
            text: (!text.is_empty()).then(|| text.into()),
            feature: match selected {
                [member] => Some(*member),
                _ => None,
            },
        }
    }

    /// The feature of `exposed` that `feature` is, or redefines.
    fn exposed_as(&self, feature: SymbolId, exposed: &BTreeSet<SymbolId>) -> Option<SymbolId> {
        std::iter::once(feature)
            .chain(self.model.redefined_transitively(feature))
            .find(|candidate| exposed.contains(candidate))
    }

    /// `name = value` of `feature` in the element of a row, or its name alone without a value.
    fn named_value(&self, row: SymbolId, feature: SymbolId) -> Option<String> {
        let value = self.feature_text(row, feature).map(|value| value.written());
        match (self.feature_name(feature), value) {
            (Some(name), Some(value)) => Some(format!("{name} = {value}")),
            (Some(name), None) => Some(name.to_owned()),
            (None, value) => value,
        }
    }

    /// The name of `feature`: its own, or the one it takes from the feature it redefines.
    fn feature_name(&self, feature: SymbolId) -> Option<&str> {
        self.model
            .declaration_of(feature)
            .and_then(|declaration| self.model.effective_name(declaration))
    }

    /// The value of `feature` in the element of a row, or the expression it is written with when
    /// that does not settle on a value. `None` when it has none.
    fn feature_text(&self, row: SymbolId, feature: SymbolId) -> Option<ValueText> {
        self.table_cell_value(row, feature)
            .map(ValueText::from)
            .or_else(|| self.authored_value(feature))
    }

    fn authored_value(&self, feature: SymbolId) -> Option<ValueText> {
        let declaration = self.model.declaration_of(feature)?;
        let value = self.model.feature_value_record(declaration)?;
        Some(ValueText::Written(value.expression_text.as_ref().into()))
    }

    /// The values that the body of an annotation gives the features of `exposed`, by path:
    /// `text`, and `totalRisk.probability` for a feature of a feature.
    fn exposed_annotation_values(
        &self,
        body: &[MetadataAnnotationValue],
        prefix: &str,
        exposed: &BTreeSet<SymbolId>,
        values: &mut Vec<(String, ValueText)>,
    ) {
        for (path, feature, entry) in self.annotation_entries(body, prefix) {
            if self.exposed_as(feature, exposed).is_none() {
                self.exposed_annotation_values(&entry.nested, &format!("{path}."), exposed, values);
            } else if let Some(value) = self.annotation_value(entry) {
                values.push((path, value));
            }
        }
    }

    /// What an entry of an annotation says: its value, or those of its own body,
    /// `probability = 0.3, impact = 0.7`.
    fn annotation_value(&self, entry: &MetadataAnnotationValue) -> Option<ValueText> {
        let element = entry.value.element;
        let evaluated = match self.evaluate(element).answer {
            QueryAnswer::Resolved(evaluation) => match evaluation.state {
                EvaluationState::Literal(value) | EvaluationState::Evaluated(value) => {
                    Some(ValueText::from(value))
                }
                _ => None,
            },
            _ => None,
        };
        evaluated
            .or_else(|| self.authored_value(element))
            .or_else(|| {
                let nested = self
                    .annotation_entries(&entry.nested, "")
                    .filter_map(|(name, _, entry)| Some((name, self.annotation_value(entry)?)))
                    .collect::<Vec<_>>();
                (!nested.is_empty()).then(|| ValueText::Written(written_values(&nested).into()))
            })
    }

    /// The entries of an annotation body that resolve, each with its path and the feature of the
    /// metadata definition it redefines.
    fn annotation_entries<'a>(
        &'a self,
        body: &'a [MetadataAnnotationValue],
        prefix: &'a str,
    ) -> impl Iterator<Item = (String, SymbolId, &'a MetadataAnnotationValue)> + 'a {
        body.iter().filter_map(move |entry| {
            let RelationshipTarget::Resolved(feature) = &entry.redefined_feature else {
                return None;
            };
            let name = self.feature_name(*feature)?;
            Some((format!("{prefix}{name}"), *feature, entry))
        })
    }
}

/// The value a cell shows: a text, or any other value as SysML writes it.
enum ValueText {
    Text(Box<str>),
    Written(Box<str>),
}

impl ValueText {
    /// As a cell of its own reads it: a text without its quotes.
    fn read(&self) -> String {
        match self {
            Self::Text(text) | Self::Written(text) => text.to_string(),
        }
    }

    /// As it stands after `name = `.
    fn written(&self) -> String {
        match self {
            Self::Text(text) => EvaluatedScalar::String(text.clone()).display_text(),
            Self::Written(text) => text.to_string(),
        }
    }
}

impl From<EvaluatedScalar> for ValueText {
    fn from(value: EvaluatedScalar) -> Self {
        match value {
            EvaluatedScalar::String(text) => Self::Text(text),
            value => Self::Written(value.display_text().into()),
        }
    }
}

fn written_values(values: &[(String, ValueText)]) -> String {
    values
        .iter()
        .map(|(name, value)| format!("{name} = {}", value.written()))
        .collect::<Vec<_>>()
        .join(", ")
}
