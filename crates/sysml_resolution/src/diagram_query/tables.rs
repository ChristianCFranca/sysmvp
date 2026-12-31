//! The cells of the columns that the rendering of a table declares. SysML 9.2.19.2.1:
//! `asElementTable` has "columns rendered by applying the columnViews in order to the Element in
//! each row". The library gives no construct that says how (7.26.4), so what a column view shows
//! of the element is decided here; see docs/spec-interpretations.md.

use std::collections::{BTreeMap, BTreeSet};

use super::{resolved_values, usable_value};
use crate::{
    ElementKind, EvaluatedScalar, EvaluationState, MetadataAnnotationValue, PublishedResolution,
    QueryAnswer, RelationshipTarget, SpecializationScope, SymbolEntry, SymbolId,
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
            .filter(|member| !self.is_library_element(**member))
            .filter_map(|member| {
                let shown = self
                    .exposed_as(*member, exposed)
                    .or_else(|| self.collected_by(*member, exposed))?;
                Some((*member, shown))
            })
            .collect::<Vec<_>>();
        // Every row lists the features in the order the model declares the exposed ones, and those
        // that one of them collects in the order the row's element declares them.
        let declared =
            |left: &SymbolId, right: &SymbolId| match (entries.get(left), entries.get(right)) {
                (Some(left), Some(right)) => {
                    self.model.location_order(&left.location, &right.location)
                }
                _ => left.cmp(right),
            };
        shown.sort_by(|(left, left_exposed), (right, right_exposed)| {
            declared(left_exposed, right_exposed).then_with(|| declared(left, right))
        });
        let features = shown.iter().filter_map(|(member, shown_as)| {
            let is_requirement = entries
                .get(member)
                .is_some_and(|entry| entry.kind.conforms_to(ElementKind::RequirementUsage));
            // Among those that a feature collects, the name tells which one it is.
            if self.exposed_as(*member, exposed).is_none() && is_requirement {
                return self.feature_name(*member).map(str::to_owned);
            }
            if named {
                return self.named_value(row, *member);
            }
            let has_value = entries.get(shown_as).is_some_and(|entry| {
                entry.kind.conforms_to(ElementKind::AttributeUsage)
                    || entry.kind.conforms_to(ElementKind::RequirementUsage)
            });
            match self.feature_text(row, *member) {
                Some(value) => Some(value.read()),
                // An attribute without a value and a requirement without a text are empty cells;
                // any other feature is there.
                None if has_value => None,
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
        let reflected = exposed.iter().filter_map(|feature| {
            let text = ValueText::Text(self.reflected_text(row, *feature)?.into());
            match self.feature_name(*feature) {
                Some(name) if named => Some(format!("{name} = {}", text.written())),
                _ => Some(text.read()),
            }
        });
        let text = (!features.is_empty())
            .then_some(features)
            .into_iter()
            .chain(annotations)
            .chain(reflected)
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

    /// The text that `element`, as an instance of its metaclass, has in `feature`. The library
    /// reflects the abstract syntax (9.2.22): `SysML::Element::documentation` is a feature of
    /// every element of a model, and `text` one of a requirement.
    pub(super) fn reflected_text(&self, element: SymbolId, feature: SymbolId) -> Option<String> {
        let reflected = ReflectedText::of(self.qualified_name(feature)?)?;
        let kind = usable_value(self.inspect(element))?.kind;
        let is_requirement = kind.conforms_to(ElementKind::RequirementUsage);
        let text = match reflected {
            ReflectedText::RequirementUsage if !is_requirement => return None,
            ReflectedText::RequirementDefinition
                if !kind.conforms_to(ElementKind::RequirementDefinition) =>
            {
                return None
            }
            _ if is_requirement => self.requirement_text(element),
            _ => self.own_documentation(element).join("\n"),
        };
        (!text.is_empty()).then_some(text)
    }

    /// Whether `feature` is one that [`Self::reflected_text`] reads.
    pub(super) fn reflects_text(&self, feature: SymbolId) -> bool {
        self.qualified_name(feature)
            .and_then(ReflectedText::of)
            .is_some()
    }

    /// The cell of a column without an expose, whose filters select among the members of the
    /// row's element: each of `selected` by name, with its value.
    pub(super) fn filtering_column_cell(&self, row: SymbolId, selected: &[SymbolId]) -> ColumnCell {
        let selected = selected
            .iter()
            .filter(|member| !self.is_library_element(**member))
            .collect::<Vec<_>>();
        let text = selected
            .iter()
            .filter_map(|member| self.named_value(row, **member))
            .collect::<Vec<_>>()
            .join(", ");
        ColumnCell {
            text: (!text.is_empty()).then(|| text.into()),
            feature: match selected.as_slice() {
                [member] => Some(**member),
                _ => None,
            },
        }
    }

    /// The feature of `exposed` that `feature` is, or redefines.
    pub(super) fn exposed_as(
        &self,
        feature: SymbolId,
        exposed: &BTreeSet<SymbolId>,
    ) -> Option<SymbolId> {
        std::iter::once(feature)
            .chain(self.model.redefined_transitively(feature))
            .find(|candidate| exposed.contains(candidate))
    }

    /// The feature of `exposed` that the library declares to collect others, `feature` among them:
    /// every actor of a case specializes `Cases::Case::actors` (8.3.11.3,
    /// checkPartUsageActorSpecialization). The library's own feature says nothing of the row.
    fn collected_by(&self, feature: SymbolId, exposed: &BTreeSet<SymbolId>) -> Option<SymbolId> {
        exposed
            .iter()
            .copied()
            .filter(|candidate| self.is_library_element(*candidate))
            .find(|candidate| {
                resolved_values(
                    self.all_supertypes(feature, SpecializationScope::FeatureSpecialization),
                )
                .contains(candidate)
            })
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
            .or_else(|| self.requirement_feature_text(feature))
    }

    /// What a requirement says, the objective of a case included: its `text` (8.3.21.9).
    fn requirement_feature_text(&self, feature: SymbolId) -> Option<ValueText> {
        let QueryAnswer::Resolved(inspection) = self.inspect(feature).answer else {
            return None;
        };
        if !inspection.kind.conforms_to(ElementKind::RequirementUsage) {
            return None;
        }
        let text = self.requirement_text(feature);
        (!text.is_empty()).then(|| ValueText::Text(text.into()))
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

/// The features of the reflective abstract syntax whose value is the documentation of an element.
#[derive(Clone, Copy)]
enum ReflectedText {
    Documentation,
    RequirementDefinition,
    RequirementUsage,
}

impl ReflectedText {
    fn of(qualified_name: &str) -> Option<Self> {
        match qualified_name {
            "KerML::Root::Element::documentation" => Some(Self::Documentation),
            "SysML::Systems::RequirementDefinition::text" => Some(Self::RequirementDefinition),
            "SysML::Systems::RequirementUsage::text" => Some(Self::RequirementUsage),
            _ => None,
        }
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
