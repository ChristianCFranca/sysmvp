//! The columns a person can choose for a table: those its rendering declares now, and those the
//! elements in its rows could fill. An editor offers these instead of asking for the names of
//! library features; the cells of each are here, so a table shows a column before it is written.

use std::collections::{BTreeMap, BTreeSet};

use super::resolved_values;
use crate::{
    ElementKind, ElementSource, PublishedResolution, QueryAnswer, RelationshipTarget, SymbolEntry,
    SymbolId, ViewExposureTarget, ViewFilterPredicate, ViewFilterTarget,
};

/// What the columns of a table are and could be. Cells are in the order of the rows asked about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumns {
    /// The columns the rendering declares, in their order.
    pub declared: Box<[DeclaredTableColumn]>,
    /// The columns that the elements of the rows can fill.
    pub options: Box<[TableColumnOption]>,
}

/// A column of a table that is not written yet, or one that is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChosenTableColumn {
    /// The column that this view declares.
    Declared(SymbolId),
    /// A column that exposes this feature.
    Exposing(SymbolId),
}

/// A column that the rendering of a table declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredTableColumn {
    pub view: SymbolId,
    /// The option, by index, that this column is. `None` for any other column.
    pub option: Option<usize>,
    /// What the column exposes that the model does not have, as written.
    pub not_found: Box<[Box<str>]>,
}

/// A column a table could have: the one feature it exposes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableColumnOption {
    pub feature: SymbolId,
    pub kind: TableColumnKind,
    pub cells: Box<[Option<Box<str>>]>,
}

/// What a column a table could have shows of the element in a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TableColumnKind {
    CaseSubject,
    CaseActors,
    CaseObjective,
    RequirementSubject,
    RequirementActors,
    RequirementStakeholders,
    RequirementConcerns,
    /// The `doc` of the element itself.
    Documentation,
    /// The value of an attribute that `of` declares.
    Attribute {
        of: SymbolId,
    },
    /// What the annotations of the element by the metadata definition `of` say.
    Metadata {
        of: SymbolId,
    },
}

impl TableColumnKind {
    /// The columns that every case, every requirement or every element can have, each with the
    /// library feature it exposes.
    const STANDARD: [(Self, &'static str); 8] = [
        (Self::CaseSubject, "Cases::Case::subj"),
        (Self::CaseActors, "Cases::Case::actors"),
        (Self::CaseObjective, "Cases::Case::obj"),
        (
            Self::RequirementSubject,
            "Requirements::RequirementCheck::subj",
        ),
        (
            Self::RequirementActors,
            "Requirements::RequirementCheck::actors",
        ),
        (
            Self::RequirementStakeholders,
            "Requirements::RequirementCheck::stakeholders",
        ),
        (
            Self::RequirementConcerns,
            "Requirements::RequirementCheck::concerns",
        ),
        (Self::Documentation, "SysML::Element::documentation"),
    ];

    /// Whether an element of `kind` can fill the column.
    fn fits(self, kind: ElementKind) -> bool {
        match self {
            Self::CaseSubject | Self::CaseActors | Self::CaseObjective => {
                kind.conforms_to(ElementKind::CaseDefinition)
                    || kind.conforms_to(ElementKind::CaseUsage)
            }
            Self::RequirementSubject
            | Self::RequirementActors
            | Self::RequirementStakeholders
            | Self::RequirementConcerns => {
                kind.conforms_to(ElementKind::RequirementDefinition)
                    || kind.conforms_to(ElementKind::RequirementUsage)
            }
            Self::Documentation | Self::Attribute { .. } | Self::Metadata { .. } => true,
        }
    }
}

/// The features an element has, each under every feature a column could name it by.
type Members = BTreeMap<SymbolId, BTreeSet<SymbolId>>;

impl PublishedResolution {
    /// The columns of the table of `view`, whose rows show `rows`.
    pub fn table_columns(&self, view: SymbolId, rows: &[SymbolId]) -> TableColumns {
        let elements = resolved_values(self.all_elements());
        let standard = |symbol: &SymbolId, sources: &BTreeMap<SymbolId, ElementSource>| {
            sources.get(symbol) == Some(&ElementSource::StandardLibrary)
        };
        let mut sources = BTreeMap::new();
        let mut entries = BTreeMap::new();
        for element in elements {
            sources.insert(element.entry.identity, element.source);
            entries.insert(element.entry.identity, element.entry);
        }
        let mut children = BTreeMap::<SymbolId, Vec<SymbolId>>::new();
        for entry in entries.values() {
            if let Some(owner) = entry.owner {
                children.entry(owner).or_default().push(entry.identity);
            }
        }
        let members = rows
            .iter()
            .map(|row| self.members_by_feature(*row, &children))
            .collect::<Vec<_>>();

        let mut offered = TableColumnKind::STANDARD
            .into_iter()
            .filter(|(kind, _)| {
                rows.iter()
                    .filter_map(|row| entries.get(row))
                    .any(|entry| kind.fits(entry.kind))
            })
            .filter_map(|(kind, feature)| Some((self.library_feature(feature)?, kind)))
            .collect::<Vec<_>>();
        offered.extend(
            self.attribute_columns(&members, &entries, |symbol| standard(symbol, &sources)),
        );
        offered.extend(self.metadata_columns(rows, &entries));
        let options = offered
            .into_iter()
            .map(|(feature, kind)| TableColumnOption {
                feature,
                kind,
                cells: rows
                    .iter()
                    .zip(&members)
                    .map(|(row, members)| {
                        let none = BTreeSet::new();
                        self.exposing_column_cell(
                            *row,
                            members.get(&feature).unwrap_or(&none),
                            &BTreeSet::from([feature]),
                            &entries,
                        )
                        .text
                    })
                    .collect(),
            })
            .collect::<Box<[_]>>();
        TableColumns {
            declared: self.declared_columns(view, &options),
            options,
        }
    }

    /// What the `Text` column that a table has of its own shows for each of `rows` beside the
    /// columns `chosen`. `None` where the table has no such column.
    pub fn automatic_text_column(
        &self,
        rows: &[SymbolId],
        chosen: &[ChosenTableColumn],
    ) -> Option<Box<[Option<Box<str>>]>> {
        let entries = resolved_values(self.all_elements())
            .iter()
            .map(|element| (element.entry.identity, element.entry.clone()))
            .collect();
        let mut features = BTreeSet::new();
        for column in chosen {
            match column {
                ChosenTableColumn::Exposing(feature) => {
                    features.insert(*feature);
                }
                ChosenTableColumn::Declared(view) => {
                    // A column that only filters exposes nothing.
                    let filters_only = matches!(
                        self.view_specification(*view).answer,
                        QueryAnswer::Resolved(specification) if specification.exposures.is_empty()
                    );
                    if let (false, QueryAnswer::Resolved(exposed)) =
                        (filters_only, self.view_exposed_elements(*view).answer)
                    {
                        features.extend(exposed.elements.iter().copied());
                    }
                }
            }
        }
        let exposed = rows.iter().copied().collect();
        let texts = self.automatic_table_texts(&exposed, &entries, &features)?;
        Some(
            rows.iter()
                .map(|row| texts.get(row).map(|text| text.as_str().into()))
                .collect(),
        )
    }

    /// The titles of the columns of the table `view` shows, in order: the name of each, or the
    /// one the table gives a column without a name.
    pub fn table_column_titles(&self, view: SymbolId) -> Box<[Box<str>]> {
        let QueryAnswer::Resolved(Some(rendering)) = self.view_rendering(view).answer else {
            return Box::default();
        };
        self.table_column_views(rendering.owned_rendering, rendering.referenced_rendering)
            .into_iter()
            .map(|column| column.title)
            .collect()
    }

    /// How text inside `scope`, a view or a rendering, names the feature that a column exposes or
    /// the library's table.
    pub fn table_column_path(&self, scope: SymbolId, feature: SymbolId) -> Option<Box<str>> {
        let usual = TableColumnKind::STANDARD
            .into_iter()
            .map(|(_, name)| name)
            .chain([crate::TableColumnsPlan::TABLE])
            .find(|name| self.library_feature(name) == Some(feature));
        self.model.path_from(
            self.model.declaration_of(scope)?,
            self.model.declaration_of(feature)?,
            usual,
        )
    }

    /// The feature a qualified library name names.
    fn library_feature(&self, qualified: &str) -> Option<SymbolId> {
        self.model
            .library_element(qualified)
            .and_then(|declaration| self.model.symbol_id(declaration))
    }

    /// The members of the element of a row, by the features each of them is: itself, those it
    /// redefines, and those of the library that collect it.
    fn members_by_feature(
        &self,
        row: SymbolId,
        children: &BTreeMap<SymbolId, Vec<SymbolId>>,
    ) -> Members {
        let candidates = resolved_values(self.effective_features(row))
            .iter()
            .map(|member| member.identity)
            .chain(children.get(&row).into_iter().flatten().copied())
            .collect::<BTreeSet<_>>();
        let mut members = Members::new();
        for member in candidates {
            let collecting = if self.is_library_element(member) {
                Vec::new()
            } else {
                resolved_values(
                    self.all_supertypes(member, crate::SpecializationScope::FeatureSpecialization),
                )
                .iter()
                .copied()
                .filter(|feature| self.is_library_element(*feature))
                .collect()
            };
            for feature in std::iter::once(member)
                .chain(self.model.redefined_transitively(member))
                .chain(collecting)
            {
                members.entry(feature).or_default().insert(member);
            }
        }
        members
    }

    /// A column for each attribute the elements have, named by the declaration that gives it to
    /// all of them: `:>> mass` in a part is the `mass` of its definition. Attributes of the
    /// standard library itself describe the language, not the system.
    fn attribute_columns(
        &self,
        members: &[Members],
        entries: &BTreeMap<SymbolId, SymbolEntry>,
        standard: impl Fn(&SymbolId) -> bool,
    ) -> Vec<(SymbolId, TableColumnKind)> {
        let mut attributes = members
            .iter()
            .flat_map(BTreeMap::keys)
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter_map(|feature| {
                let entry = entries.get(&feature)?;
                let general = |feature: &SymbolId| {
                    entries
                        .get(feature)
                        .is_some_and(|entry| entry.kind.conforms_to(ElementKind::AttributeUsage))
                        && !standard(feature)
                };
                let declares = general(&feature)
                    && entry.name.is_some()
                    && !self
                        .model
                        .redefined_transitively(feature)
                        .iter()
                        .any(general);
                declares.then_some((entry, entry.owner?))
            })
            .collect::<Vec<_>>();
        attributes.sort_by(|(left, _), (right, _)| {
            self.model.location_order(&left.location, &right.location)
        });
        attributes
            .into_iter()
            .map(|(entry, of)| (entry.identity, TableColumnKind::Attribute { of }))
            .collect()
    }

    /// A column for each feature that an annotation of the elements gives a value.
    fn metadata_columns(
        &self,
        rows: &[SymbolId],
        entries: &BTreeMap<SymbolId, SymbolEntry>,
    ) -> Vec<(SymbolId, TableColumnKind)> {
        let mut features = BTreeSet::new();
        for row in rows {
            for annotation in resolved_values(self.metadata_annotations(*row)) {
                features.extend(annotation.body.iter().filter_map(|entry| {
                    match entry.redefined_feature {
                        RelationshipTarget::Resolved(feature) => Some(feature),
                        _ => None,
                    }
                }));
            }
        }
        let mut features = features
            .into_iter()
            .filter_map(|feature| {
                let entry = entries.get(&feature)?;
                Some((entry, entry.owner?))
            })
            .collect::<Vec<_>>();
        features.sort_by(|(left, _), (right, _)| {
            self.model.location_order(&left.location, &right.location)
        });
        features
            .into_iter()
            .map(|(entry, of)| (entry.identity, TableColumnKind::Metadata { of }))
            .collect()
    }

    fn declared_columns(
        &self,
        view: SymbolId,
        options: &[TableColumnOption],
    ) -> Box<[DeclaredTableColumn]> {
        let QueryAnswer::Resolved(Some(rendering)) = self.view_rendering(view).answer else {
            return Box::default();
        };
        self.table_column_views(rendering.owned_rendering, rendering.referenced_rendering)
            .into_iter()
            .map(|column| {
                let column = column.entry.identity;
                let QueryAnswer::Resolved(specification) = self.view_specification(column).answer
                else {
                    return DeclaredTableColumn {
                        view: column,
                        option: None,
                        not_found: Box::default(),
                    };
                };
                DeclaredTableColumn {
                    view: column,
                    option: options
                        .iter()
                        .position(|option| self.is_option(&specification, option)),
                    not_found: specification
                        .exposures
                        .iter()
                        .filter(|exposure| exposure.target == ViewExposureTarget::Unresolved)
                        .filter_map(|exposure| self.model.exposed_path(exposure.exposure))
                        .collect(),
                }
            })
            .collect()
    }

    /// Whether a column shows what `option` shows: it exposes that feature alone, or it lists the
    /// actors by what they are, `filter @SysML::PartUsage;`.
    fn is_option(&self, column: &crate::ViewSpecification, option: &TableColumnOption) -> bool {
        let own = column
            .filters
            .iter()
            .filter(|filter| filter.source == crate::ViewFilterSource::View)
            .collect::<Vec<_>>();
        match (column.exposures.as_ref(), own.as_slice()) {
            ([exposure], []) => {
                exposure.target == ViewExposureTarget::Resolved(option.feature)
                    && !exposure.wildcard
                    && !exposure.recursive
                    && exposure.filters.is_empty()
            }
            ([], [filter]) => {
                option.kind == TableColumnKind::CaseActors
                    && match filter.predicate {
                        ViewFilterPredicate::Metadata(ViewFilterTarget::Resolved(metaclass)) => {
                            self.model
                                .declaration_of(metaclass)
                                .and_then(|id| self.model.standard_element_classification(id))
                                == Some(ElementKind::PartUsage)
                        }
                        _ => false,
                    }
            }
            _ => false,
        }
    }
}
