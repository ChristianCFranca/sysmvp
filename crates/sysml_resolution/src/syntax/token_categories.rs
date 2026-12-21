//! SysML element categories for editor highlighting: which declared name is a definition, a
//! usage, a requirement, a metadata element or an enumerated value, and where each `doc` sits.
//!
//! [`super::token_ranges`] is a hand-written descent that predates the parser's visitor and
//! names spans by coarse roles. This pass refines it with the categories a modeller reads a
//! SysML text by. It is built on the parser's [`Visitor`], so every scope that can own a `doc`,
//! a requirement or an enumerated value is reached by the default walk rather than by a case
//! someone remembered to write.
//!
//! Every declaration kind the visitor knows pushes a frame naming its category. The frame is
//! *armed* until the first name the walk meets inside it -- the declaration's own
//! `Identification` -- and that name (short name and name) gets the frame's category. Nested
//! declarations push their own frames, so their names never reach the outer one.

use sysml_v2_parser::ast::visit::*;
use sysml_v2_parser::ast::*;
use sysml_v2_parser::{ParsedDocument, QualifiedReferenceId};

use super::SyntaxRole;

/// One categorised span, as byte offsets into the parsed source.
pub(super) struct CategorySpan {
    pub start: usize,
    pub end: usize,
    pub role: SyntaxRole,
}

struct Frame {
    role: Option<SyntaxRole>,
    armed: bool,
}

struct Collector<'d> {
    document: &'d ParsedDocument,
    frames: Vec<Frame>,
    capturing: Option<SyntaxRole>,
    out: Vec<CategorySpan>,
}

impl Collector<'_> {
    fn push_span(&mut self, span: &Span, role: SyntaxRole) {
        if span.len > 0 {
            self.out.push(CategorySpan {
                start: span.offset,
                end: span.offset + span.len,
                role,
            });
        }
    }

    fn push_reference(&mut self, reference: QualifiedReferenceId, role: SyntaxRole) {
        if let Some(view) = self.document.qualified_reference(reference) {
            let span = view.metadata.span;
            self.push_span(&span, role);
        }
    }

    fn enter(&mut self, role: Option<SyntaxRole>) {
        self.frames.push(Frame {
            role,
            armed: role.is_some(),
        });
    }

    fn leave(&mut self) {
        self.frames.pop();
    }

    /// The category of the declaration whose own name has not been seen yet, if the innermost
    /// frame is one. Disarms that frame: a declaration has one identification.
    fn take_armed(&mut self) -> Option<SyntaxRole> {
        let frame = self.frames.last_mut()?;
        if !frame.armed {
            return None;
        }
        frame.armed = false;
        frame.role
    }
}

/// Declaration kinds and the category their declared name belongs to.
macro_rules! declarations {
    ($($visit:ident, $walk:ident, $node:ty => $role:expr;)*) => {
        $(
            fn $visit(&mut self, node: &Node<$node>) {
                self.enter($role);
                $walk(self, node);
                self.leave();
            }
        )*
    };
}

const DEFINITION: Option<SyntaxRole> = Some(SyntaxRole::Definition);
const USAGE: Option<SyntaxRole> = Some(SyntaxRole::Usage);
const REQUIREMENT: Option<SyntaxRole> = Some(SyntaxRole::Requirement);
const METADATA: Option<SyntaxRole> = Some(SyntaxRole::Metadata);
const ENUM_VALUE: Option<SyntaxRole> = Some(SyntaxRole::EnumeratedValue);
/// A frame that owns no name of its own but must keep nested names from reaching its parent.
const OPAQUE: Option<SyntaxRole> = None;

impl Visitor for Collector<'_> {
    declarations! {
        // Definitions.
        visit_part_def, walk_part_def, PartDef => DEFINITION;
        visit_attribute_def, walk_attribute_def, AttributeDef => DEFINITION;
        visit_item_def, walk_item_def, ItemDef => DEFINITION;
        visit_individual_def, walk_individual_def, IndividualDef => DEFINITION;
        visit_port_def, walk_port_def, PortDef => DEFINITION;
        visit_interface_def, walk_interface_def, InterfaceDef => DEFINITION;
        visit_connection_def, walk_connection_def, ConnectionDef => DEFINITION;
        visit_occurrence_def, walk_occurrence_def, OccurrenceDef => DEFINITION;
        visit_action_def, walk_action_def, ActionDef => DEFINITION;
        visit_flow_def, walk_flow_def, FlowDef => DEFINITION;
        visit_allocation_def, walk_allocation_def, AllocationDef => DEFINITION;
        visit_state_def, walk_state_def, StateDef => DEFINITION;
        visit_case_def, walk_case_def, CaseDef => DEFINITION;
        visit_analysis_case_def, walk_analysis_case_def, AnalysisCaseDef => DEFINITION;
        visit_verification_case_def, walk_verification_case_def, VerificationCaseDef => DEFINITION;
        visit_use_case_def, walk_use_case_def, UseCaseDef => DEFINITION;
        visit_constraint_def, walk_constraint_def, ConstraintDef => DEFINITION;
        visit_calc_def, walk_calc_def, CalcDef => DEFINITION;
        visit_view_def, walk_view_def, ViewDef => DEFINITION;
        visit_viewpoint_def, walk_viewpoint_def, ViewpointDef => DEFINITION;
        visit_rendering_def, walk_rendering_def, RenderingDef => DEFINITION;
        visit_enum_def, walk_enum_def, EnumDef => DEFINITION;
        visit_extended_definition, walk_extended_definition, ExtendedDefinition => DEFINITION;
        visit_kerml_classifier_decl, walk_kerml_classifier_decl, KermlClassifierDecl => DEFINITION;

        // Requirements and concerns, definitions and usages alike.
        visit_requirement_def, walk_requirement_def, RequirementDef => REQUIREMENT;
        visit_requirement_usage, walk_requirement_usage, RequirementUsage => REQUIREMENT;
        visit_concern_usage, walk_concern_usage, ConcernUsage => REQUIREMENT;

        // Metadata definitions and usages.
        visit_metadata_def, walk_metadata_def, MetadataDef => METADATA;

        // Enumerated values.
        visit_enumerated_value, walk_enumerated_value, EnumeratedValue => ENUM_VALUE;

        // Usages.
        visit_part_usage, walk_part_usage, PartUsage => USAGE;
        visit_extended_usage, walk_extended_usage, ExtendedUsage => USAGE;
        visit_exhibit_state, walk_exhibit_state, ExhibitState => USAGE;
        visit_variant_usage, walk_variant_usage, VariantUsage => USAGE;
        visit_attribute_usage, walk_attribute_usage, AttributeUsage => USAGE;
        visit_default_reference_usage, walk_default_reference_usage, DefaultReferenceUsage => USAGE;
        visit_port_usage, walk_port_usage, PortUsage => USAGE;
        visit_end_decl, walk_end_decl, EndDecl => USAGE;
        visit_ref_decl, walk_ref_decl, RefDecl => USAGE;
        visit_occurrence_usage, walk_occurrence_usage, OccurrenceUsage => USAGE;
        visit_interface_usage, walk_interface_usage, InterfaceUsage => USAGE;
        visit_connection_usage_member, walk_connection_usage_member, ConnectionUsageMember => USAGE;
        visit_binding_connector_usage, walk_binding_connector_usage, BindingConnectorUsage => USAGE;
        visit_succession_usage, walk_succession_usage, SuccessionUsage => USAGE;
        visit_in_out_decl, walk_in_out_decl, InOutDecl => USAGE;
        visit_action_usage, walk_action_usage, ActionUsage => USAGE;
        visit_perform, walk_perform, Perform => USAGE;
        visit_flow_usage, walk_flow_usage, FlowUsage => USAGE;
        visit_allocation_usage, walk_allocation_usage, AllocationUsage => USAGE;
        visit_state_usage, walk_state_usage, StateUsage => USAGE;
        visit_item_usage, walk_item_usage, ItemUsage => USAGE;
        visit_enumeration_usage, walk_enumeration_usage, EnumerationUsage => USAGE;
        visit_case_usage, walk_case_usage, CaseUsage => USAGE;
        visit_analysis_case_usage, walk_analysis_case_usage, AnalysisCaseUsage => USAGE;
        visit_verification_case_usage, walk_verification_case_usage, VerificationCaseUsage => USAGE;
        visit_use_case_usage, walk_use_case_usage, UseCaseUsage => USAGE;
        visit_actor_decl, walk_actor_decl, ActorDecl => USAGE;
        visit_actor_usage, walk_actor_usage, ActorUsage => USAGE;
        visit_subject_decl, walk_subject_decl, SubjectDecl => USAGE;
        visit_constraint_usage, walk_constraint_usage, ConstraintUsage => USAGE;
        visit_calc_usage, walk_calc_usage, CalcUsage => USAGE;
        visit_return_decl, walk_return_decl, ReturnDecl => USAGE;
        visit_view_usage, walk_view_usage, ViewUsage => USAGE;
        visit_viewpoint_usage, walk_viewpoint_usage, ViewpointUsage => USAGE;
        visit_rendering_usage, walk_rendering_usage, RenderingUsage => USAGE;
        visit_kerml_feature, walk_kerml_feature, KermlFeature => USAGE;
        visit_action_node_usage_declaration, walk_action_node_usage_declaration,
            ActionNodeUsageDeclaration => USAGE;
        visit_entry_action, walk_entry_action, EntryAction => USAGE;
        visit_do_action, walk_do_action, DoAction => USAGE;
        visit_exit_action, walk_exit_action, ExitAction => USAGE;
        visit_transition, walk_transition, Transition => USAGE;
        visit_for_variable_declaration, walk_for_variable_declaration,
            ForVariableDeclaration => USAGE;

        // Annotations that own text or names but declare nothing categorised.
        visit_comment_annotation, walk_comment_annotation, CommentAnnotation => OPAQUE;
        visit_textual_representation, walk_textual_representation, TextualRepresentation => OPAQUE;
    }

    /// `doc /* ... */`: the whole element, keyword through comment body. The token layer only
    /// repaints the comment text inside it, so the `doc` keyword keeps its keyword colour.
    fn visit_doc_comment(&mut self, node: &Node<DocComment>) {
        self.push_span(&node.span, SyntaxRole::Documentation);
        self.enter(OPAQUE);
        walk_doc_comment(self, node);
        self.leave();
    }

    /// `@M`, `metadata m : M` and `metadata M about x`: the metadata type is a metadata
    /// reference wherever it is annotated, and a declared name is a metadata usage.
    fn visit_metadata_annotation(&mut self, node: &Node<MetadataAnnotation>) {
        self.push_span(&node.type_span, SyntaxRole::Metadata);
        self.enter(METADATA);
        walk_metadata_annotation(self, node);
        self.leave();
    }

    /// `metadata m : M;` as a body member: the name and the type are both metadata.
    fn visit_metadata_usage(&mut self, node: &Node<MetadataUsage>) {
        self.push_reference(node.type_reference, SyntaxRole::Metadata);
        self.enter(METADATA);
        walk_metadata_usage(self, node);
        self.leave();
    }

    fn visit_identification(&mut self, node: &Identification) {
        if self.capturing.is_none() {
            if let Some(role) = self.take_armed() {
                self.capturing = Some(role);
                walk_identification(self, node);
                self.capturing = None;
                return;
            }
        }
        walk_identification(self, node);
    }

    fn visit_declaration_name(&mut self, name: &DeclarationName) {
        let role = self.capturing.or_else(|| self.take_armed());
        if let Some(role) = role {
            self.push_span(name.span(), role);
        }
        // A declaration name is a leaf: its span and recovery state hold no nested names.
    }
}

/// Every categorised span in `document`, in source order.
pub(super) fn semantic_token_categories(document: &ParsedDocument) -> Vec<CategorySpan> {
    let mut collector = Collector {
        document,
        frames: Vec::new(),
        capturing: None,
        out: Vec::new(),
    };
    collector.visit_root_namespace(document);
    collector.out.sort_by_key(|span| (span.start, span.end));
    collector.out
}
