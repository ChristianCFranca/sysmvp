//! The view specification document over small authored models: each test asks the document for
//! one fact and compares it with what the canonical queries settled, as typed values.

use std::sync::Arc;

use sysml_query::resolved_slice::{
    ElementKind, ElementSearch, ElementSource, PublishedModel, QueryAnswer, SymbolId,
};
use sysml_query::source::{SourceKind, SourceService};
use views::trace_wire::TraceKindName;
use views::wire::{
    ComparisonOperator, ExposureObstacle, ExposureTarget, FilterOperand, FilterOrigin,
    FilterPredicate, FilterTarget, RenderingSpec, SelectionSummary,
};
use views::{view_specification, ViewSpecificationError, SCHEMA_VERSION};

const MODEL: &str = r#"package Filters {
    enum def StatusKind { enum tbc; enum done; }
    metadata def Safety { attribute isMandatory; }
    metadata def StatusInfo { attribute status : StatusKind; }
    package Parts {
        part seatBelt { @Safety { isMandatory = true; } }
        part airBag { @Safety { isMandatory = false; } }
        part wheel;
    }
    package Reqs {
        requirement <'R1'> r1 { @StatusInfo { status = StatusKind::tbc; } }
        requirement <'R2'> r2 { @StatusInfo { status = StatusKind::done; } }
    }
    view def SafetyOnly { filter @Safety; }
    view def Overview;
    rendering asList;
    view plain : Overview { expose Parts::*; render asList; }
    view mandatory { expose Parts::*; filter @Safety and (as Safety).isMandatory; }
    view inherited : SafetyOnly { expose Parts::*; }
    view bracketed { expose Reqs::**[@StatusInfo and (as StatusInfo).status != StatusKind::done]; expose Parts::wheel; }
    view missing { expose Nowhere::*; }
    view unknown { expose Parts::*; filter @Missing; }
}
"#;

fn publish(text: &str) -> Arc<PublishedModel> {
    sysml_query::Services::new()
        .publication
        .publish(
            &[SourceService::new()
                .admit(
                    "file:///views-tests/model.sysml",
                    text,
                    SourceKind::Workspace,
                )
                .expect("uri")],
            [],
        )
        .expect("published model")
}

fn view(model: &PublishedModel, qualified_name: &str) -> SymbolId {
    let QueryAnswer::Resolved(views) = model
        .inspection()
        .search_elements(ElementSearch {
            kind: ElementKind::ViewUsage,
            source: ElementSource::Workspace,
        })
        .answer
    else {
        panic!("view usages are listed");
    };
    views
        .iter()
        .find(|entry| model.qualified_name(entry.identity) == Some(qualified_name))
        .unwrap_or_else(|| panic!("view {qualified_name} exists"))
        .identity
}

fn qualified(label: &views::wire::ElementLabel) -> &str {
    label.qualified_name.as_deref().expect("a named element")
}

#[test]
fn a_plain_view_lists_its_definition_rendering_and_exposure() {
    let model = publish(MODEL);
    let document = view_specification(&model, view(&model, "Filters::plain")).expect("document");
    assert_eq!(document.schema_version, SCHEMA_VERSION);
    assert_eq!(document.view.name.as_deref(), Some("plain"));
    let source = document
        .view
        .source
        .as_ref()
        .expect("the view has a source");
    assert_eq!(source.uri, "file:///views-tests/model.sysml");
    assert_eq!(
        document
            .definitions
            .iter()
            .map(qualified)
            .collect::<Vec<_>>(),
        ["Filters::Overview"]
    );
    let RenderingSpec::Resolved { rendering, .. } = &document.rendering else {
        panic!("the view renders asList: {:?}", document.rendering);
    };
    assert_eq!(qualified(rendering), "Filters::asList");
    let [exposure] = document.exposures.as_slice() else {
        panic!("one expose");
    };
    let ExposureTarget::Resolved { element, .. } = &exposure.target else {
        panic!("the expose resolves");
    };
    assert_eq!(qualified(element), "Filters::Parts");
    assert!(exposure.wildcard && !exposure.recursive);
    assert_eq!(exposure.candidates, 3);
    assert_eq!(exposure.selected, Some(3));
    assert_eq!(exposure.exposed, Some(3));
    assert!(document.filters.is_empty());
    assert_eq!(
        document.selection,
        SelectionSummary {
            candidates: 3,
            excluded: 0,
            undecided: 0,
            exposed: 3
        }
    );
    assert!(document.obstacles.is_empty());
}

#[test]
fn a_view_without_render_says_so() {
    let model = publish(MODEL);
    let document =
        view_specification(&model, view(&model, "Filters::mandatory")).expect("document");
    assert_eq!(document.rendering, RenderingSpec::None);
    assert!(document.definitions.is_empty());
}

#[test]
fn view_filters_keep_their_typed_structure_and_the_selection_counts_come_from_the_model() {
    let model = publish(MODEL);
    let document =
        view_specification(&model, view(&model, "Filters::mandatory")).expect("document");
    let [filter] = document.filters.as_slice() else {
        panic!("one filter: {:?}", document.filters);
    };
    assert_eq!(filter.origin, FilterOrigin::View);
    assert_eq!(qualified(&filter.owner), "Filters::mandatory");
    let FilterPredicate::And { left, right } = &filter.predicate else {
        panic!("a conjunction: {:?}", filter.predicate);
    };
    let FilterPredicate::Metadata {
        target: FilterTarget::Resolved { element, .. },
    } = left.as_ref()
    else {
        panic!("@Safety: {left:?}");
    };
    assert_eq!(qualified(element), "Filters::Safety");
    let FilterPredicate::Truthy { operand } = right.as_ref() else {
        panic!("(as Safety).isMandatory: {right:?}");
    };
    let FilterOperand::MetadataFeature {
        metadata, feature, ..
    } = operand.as_ref()
    else {
        panic!("(as Safety).isMandatory: {operand:?}");
    };
    assert_eq!(qualified(metadata), "Filters::Safety");
    assert_eq!(qualified(feature), "Filters::Safety::isMandatory");
    assert_eq!(
        document.selection,
        SelectionSummary {
            candidates: 3,
            excluded: 2,
            undecided: 0,
            exposed: 1
        }
    );
    assert_eq!(document.exposures[0].exposed, Some(1));
}

#[test]
fn inherited_filters_name_the_definition_that_writes_them() {
    let model = publish(MODEL);
    let document =
        view_specification(&model, view(&model, "Filters::inherited")).expect("document");
    let [filter] = document.filters.as_slice() else {
        panic!("one inherited filter: {:?}", document.filters);
    };
    assert_eq!(filter.origin, FilterOrigin::Inherited);
    assert_eq!(qualified(&filter.owner), "Filters::SafetyOnly");
    assert_eq!(document.selection.exposed, 2);
    assert_eq!(document.selection.excluded, 1);
}

#[test]
fn bracketed_conditions_belong_to_their_exposure() {
    let model = publish(MODEL);
    let document =
        view_specification(&model, view(&model, "Filters::bracketed")).expect("document");
    assert!(
        document.filters.is_empty(),
        "an expose's condition is not a view filter"
    );
    let [requirements, wheel] = document.exposures.as_slice() else {
        panic!(
            "two exposes in declaration order: {:#?}",
            document.exposures
        );
    };
    let [filter] = requirements.filters.as_slice() else {
        panic!("one bracketed condition");
    };
    assert_eq!(filter.origin, FilterOrigin::Expose);
    let FilterPredicate::And { right, .. } = &filter.predicate else {
        panic!("@StatusInfo and ...: {:?}", filter.predicate);
    };
    let FilterPredicate::Compare {
        operator: ComparisonOperator::Ne,
        left,
        right,
    } = right.as_ref()
    else {
        panic!("status != done: {:?}", filter.predicate);
    };
    let (FilterOperand::MetadataFeature { feature, .. }, FilterOperand::Element { element, .. }) =
        (left.as_ref(), right.as_ref())
    else {
        panic!("status != done: {:?}", filter.predicate);
    };
    assert_eq!(qualified(feature), "Filters::StatusInfo::status");
    assert_eq!(qualified(element), "Filters::StatusKind::done");
    // A recursive expose names the nested members too; the bracket keeps one requirement.
    assert!(requirements.candidates > 1);
    assert_eq!(requirements.selected, Some(1));
    assert_eq!(requirements.exposed, Some(1));
    assert!(!wheel.wildcard && wheel.filters.is_empty());
    assert_eq!(wheel.exposed, Some(1));
    assert_eq!(document.selection.exposed, 2);
}

/// The names a frame writes find the element where the view's text is, quoted where the grammar
/// asks for it. An expose and a render give the path; a condition gives the name alone where an
/// import or the enclosing namespace shows it, else behind the outermost namespace that shows it.
#[test]
fn names_are_spelled_as_they_read_back_where_the_view_is_declared() {
    let model = publish(
        r#"package Library {
    public import Inner::*;
    package Inner { metadata def Open; metadata def Mark { attribute 'is set'; } }
}
package 'Design Model' { package parts { part station; } }
package Views {
    private import Library::Mark;
    private import 'Design Model'::*;
    package Tables {
        rendering asList;
        view marked { expose parts::*; filter @Library::Open or (as Mark).'is set'; render asList; }
    }
}
"#,
    );
    let document =
        view_specification(&model, view(&model, "Views::Tables::marked")).expect("document");
    let ExposureTarget::Resolved { path, .. } = &document.exposures[0].target else {
        panic!("the expose resolves: {:?}", document.exposures[0]);
    };
    assert_eq!(path, "'Design Model'::parts");
    let RenderingSpec::Resolved { path, .. } = &document.rendering else {
        panic!("the view renders asList: {:?}", document.rendering);
    };
    assert_eq!(path, "asList");
    let FilterPredicate::Or { left, right } = &document.filters[0].predicate else {
        panic!("a disjunction: {:?}", document.filters[0]);
    };
    let FilterPredicate::Metadata {
        target: FilterTarget::Resolved { spelling, .. },
    } = left.as_ref()
    else {
        panic!("@Library::Open: {left:?}");
    };
    assert_eq!(spelling, "Library::Open");
    let FilterPredicate::Truthy { operand } = right.as_ref() else {
        panic!("(as Mark).'is set': {right:?}");
    };
    let FilterOperand::MetadataFeature {
        metadata_spelling,
        feature_spelling,
        ..
    } = operand.as_ref()
    else {
        panic!("(as Mark).'is set': {operand:?}");
    };
    assert_eq!(
        (metadata_spelling.as_str(), feature_spelling.as_str()),
        ("Mark", "'is set'")
    );
}

#[test]
fn an_elements_short_name_is_carried_for_display() {
    let model = publish(MODEL);
    let document =
        view_specification(&model, view(&model, "Filters::bracketed")).expect("document");
    // Exposure targets are labelled like every other element: the short name rides along.
    let model = publish(&MODEL.replace("expose Parts::wheel;", "expose Reqs::r1;"));
    let relabelled =
        view_specification(&model, view(&model, "Filters::bracketed")).expect("document");
    let ExposureTarget::Resolved { element, .. } = &relabelled.exposures[1].target else {
        panic!("the second expose resolves");
    };
    assert_eq!(element.short_name.as_deref(), Some("R1"));
    let ExposureTarget::Resolved { element, .. } = &document.exposures[1].target else {
        panic!("the second expose resolves");
    };
    assert_eq!(element.short_name, None);
}

#[test]
fn an_unresolved_expose_is_an_explicit_obstacle_not_an_empty_view() {
    let model = publish(MODEL);
    let document = view_specification(&model, view(&model, "Filters::missing")).expect("document");
    assert_eq!(document.exposures[0].target, ExposureTarget::Unresolved);
    assert!(
        matches!(
            document.obstacles.as_slice(),
            [ExposureObstacle::ExposureUnresolved { .. }]
        ),
        "{:?}",
        document.obstacles
    );
    assert_eq!(document.selection.exposed, 0);
}

#[test]
fn an_unresolved_filter_name_keeps_candidates_undecided() {
    let model = publish(MODEL);
    let document = view_specification(&model, view(&model, "Filters::unknown")).expect("document");
    let FilterPredicate::Metadata { target } = &document.filters[0].predicate else {
        panic!("@Missing");
    };
    assert_eq!(target, &FilterTarget::Unresolved);
    assert_eq!(document.selection.undecided, 3);
    assert_eq!(document.selection.exposed, 0);
    assert!(!document.obstacles.is_empty());
}

#[test]
fn an_element_that_is_not_a_view_has_no_specification() {
    let model = publish(MODEL);
    let QueryAnswer::Resolved(parts) = model
        .inspection()
        .search_elements(ElementSearch {
            kind: ElementKind::PartUsage,
            source: ElementSource::Workspace,
        })
        .answer
    else {
        panic!("parts are listed");
    };
    let error = view_specification(&model, parts[0].identity).expect_err("a part is not a view");
    assert_ne!(error, ViewSpecificationError::Ambiguous);
}

#[test]
fn a_tree_diagram_says_which_of_its_elements_is_above_which() {
    let text = "package Kettle {
        requirement shutOff { requirement quietly; }
        action boil { action heat; }
        part def Base { perform boil; }
        part base : Base;
        part spare;
        satisfy shutOff by boil;
        dependency from spare to boil;
        view tree : StandardViewDefinitions::GeneralView {
            expose shutOff;
            expose shutOff::quietly;
            expose boil;
            expose base;
            expose spare;
            expose boil::*;
            render Views::asTreeDiagram { attribute showCompartments = false; }
        }
        view whole : StandardViewDefinitions::GeneralView {
            expose boil;
            render Views::asTreeDiagram { attribute showCompartments = true; }
        }
        view plain : StandardViewDefinitions::GeneralView {
            expose shutOff;
            expose boil;
            render Views::asTreeDiagram;
        }
        view other : StandardViewDefinitions::GeneralView { expose boil; }
    }";
    let library = "standard library package Views { abstract rendering renderings;
        rendering asTreeDiagram :> renderings; }
        standard library package StandardViewDefinitions { view def GeneralView; }";
    let admit = |uri, text, kind| SourceService::new().admit(uri, text, kind).expect("uri");
    let model = sysml_query::Services::new()
        .publication
        .publish(
            &[
                admit(
                    "file:///views-tests/model.sysml",
                    text,
                    SourceKind::Workspace,
                ),
                admit(
                    "file:///library/Views.sysml",
                    library,
                    SourceKind::StandardLibrary,
                ),
            ],
            [],
        )
        .expect("published model");
    let tree = |name| {
        view_specification(&model, view(&model, &format!("Kettle::{name}")))
            .expect("a specification")
            .tree
    };
    let shown = tree("tree").expect("a tree");
    assert!(!shown.compartments);
    let line = |at: usize| {
        text.lines()
            .nth(shown.elements[at].range[0] as usize)
            .unwrap()
            .trim()
    };
    let mut links = shown
        .links
        .iter()
        .map(|link| {
            let kind = serde_json::to_value(link.kind).unwrap();
            format!(
                "{} | {} | {}",
                line(link.lower),
                kind.as_str().unwrap(),
                line(link.upper)
            )
        })
        .collect::<Vec<_>>();
    links.sort();
    let shut_off = "requirement shutOff { requirement quietly; }";
    let boil = "action boil { action heat; }";
    assert_eq!(
        links,
        [
            format!("{boil} | satisfy | {shut_off}"),
            format!("part base : Base; | perform | {boil}"),
            format!("part spare; | dependency | {boil}"),
            // Both are declared on one line.
            format!("{shut_off} | subrequirement | {shut_off}"),
        ]
    );
    // Each says where it is declared, also inside another element.
    let declared = |kind| {
        let link = shown.links.iter().find(|link| link.kind == kind).unwrap();
        let [line, start, ..] = link.source.range;
        &text.lines().nth(line as usize).unwrap()[start as usize..]
    };
    assert_eq!(declared(TraceKindName::Satisfy), "satisfy shutOff by boil;");
    assert_eq!(declared(TraceKindName::Perform), "perform boil; }");
    // `heat` is exposed with the other members of `boil` and not by its name.
    assert_eq!(shown.elements.len(), 5);

    assert!(tree("whole").expect("a tree").compartments);
    // Without the attribute it is a General View as any other, however it is rendered.
    assert_eq!(tree("plain"), None);
    assert_eq!(tree("other"), None);
}
