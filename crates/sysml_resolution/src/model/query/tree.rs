//! What each namespace declares: see [`crate::tree_query`].

use source_identity::SourceRole;
use sysml_contract::ElementKind;

use crate::lower::facts::{AnnotationForm, ParameterDirection};
use crate::model::element_kind::element_kind;
use crate::model::resolver::SemanticModel;
use crate::model::span::document_range;
use crate::model::{DeclarationId, DeclarationKind, ReferenceKind};
use crate::tree_query::{TreeContent, TreeElement, TreeKind, TreePath};
use crate::{DocumentId, FeatureDirection, SymbolId, TextPosition};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// A modeller names it or relates others with it.
    Declaration,
    /// It only supports the others.
    Support,
}

impl<D> SemanticModel<D> {
    /// The elements no other one owns: those of the workspace, or those of its libraries.
    pub(crate) fn tree_roots(&self, libraries: bool, content: TreeContent) -> Box<[TreeElement]> {
        let mut roots: Vec<_> = (0..self.storage.declarations.len())
            .filter_map(|index| DeclarationId::from_index(index).ok())
            .filter(|id| self.is_root(*id, libraries))
            .filter_map(|id| self.tree_element(id, content))
            .collect();
        roots.sort_by(|left, right| {
            self.document_order(left.location.document, right.location.document)
                .then_with(|| left.declaration_range.cmp(&right.declaration_range))
                .then_with(|| left.identity.cmp(&right.identity))
        });
        roots.into_boxed_slice()
    }

    /// Whether the publication holds a library beside the workspace.
    pub(crate) fn tree_has_libraries(&self) -> bool {
        (0..self.storage.declarations.len())
            .filter_map(|index| DeclarationId::from_index(index).ok())
            .any(|id| self.is_root(id, true))
    }

    /// The files of the workspace, those that declare nothing included.
    pub(crate) fn tree_sources(&self) -> Box<[DocumentId]> {
        self.storage
            .documents
            .iter()
            .enumerate()
            .filter(|(_, document)| document.role == SourceRole::Workspace)
            .filter_map(|(index, _)| DocumentId::from_index(index))
            .collect()
    }

    /// The members of one element in source order, or `None` when the symbol is not declared.
    pub(crate) fn tree_members(
        &self,
        symbol: SymbolId,
        content: TreeContent,
    ) -> Option<Box<[TreeElement]>> {
        let id = self.declaration_of(symbol)?;
        Some(
            self.child_declarations(id)
                .iter()
                .filter_map(|member| self.tree_element(*member, content))
                .collect(),
        )
    }

    /// The innermost listed element around a position, and what owns it.
    pub(crate) fn tree_path(
        &self,
        document: &str,
        position: TextPosition,
        content: TreeContent,
    ) -> Option<TreePath> {
        let document = self.documents.document(&self.storage, document)?;
        let innermost = self
            .documents
            .positions(document)?
            .spans
            .innermost_containing(position)?;
        self.path_to(innermost, content)
    }

    /// One element and what owns it, or its innermost owner the tree lists.
    pub(crate) fn tree_path_to(&self, symbol: SymbolId, content: TreeContent) -> Option<TreePath> {
        self.path_to(self.declaration_of(symbol)?, content)
    }

    /// Visits every element the tree lists, each after what owns it and in source order. `visit`
    /// receives the element last, after its owners from the outermost.
    pub(crate) fn tree_visit(
        &self,
        libraries: bool,
        content: TreeContent,
        mut visit: impl FnMut(&[TreeElement]),
    ) {
        let mut path: Vec<TreeElement> = Vec::new();
        for root in self.tree_roots(libraries, content) {
            let Some(id) = self.declaration_of(root.identity) else {
                continue;
            };
            path.push(root);
            visit(&path);
            // What is still to visit below each element of the path.
            let mut levels = vec![self.child_declarations(id).iter()];
            while let Some(level) = levels.last_mut() {
                let Some(member) = level.next() else {
                    levels.pop();
                    path.pop();
                    continue;
                };
                if let Some(element) = self.tree_element(*member, content) {
                    path.push(element);
                    visit(&path);
                    levels.push(self.child_declarations(*member).iter());
                }
            }
        }
    }

    /// The text of an element that is a comment, or of the documentation it owns.
    pub(crate) fn tree_documentation(&self, symbol: SymbolId) -> Box<[&str]> {
        let Some(id) = self.declaration_of(symbol) else {
            return Box::default();
        };
        let owner = self.storage.declaration(id).and_then(|it| it.owner);
        let own = owner
            .into_iter()
            .flat_map(|owner| self.documentation_records(owner))
            .filter(|record| record.element == id);
        let owned = self
            .documentation_records(id)
            .filter(|record| record.form == AnnotationForm::Documentation);
        own.chain(owned)
            .filter_map(|record| self.storage.symbol(record.text))
            .collect()
    }

    fn path_to(&self, innermost: DeclarationId, content: TreeContent) -> Option<TreePath> {
        let owner = |id: &DeclarationId| self.storage.declaration(*id)?.owner;
        let mut owners: Vec<_> = std::iter::successors(Some(innermost), owner).collect();
        owners.reverse();
        // No row leads to the members of an element that is not listed.
        let elements: Box<[_]> = owners
            .iter()
            .map_while(|id| self.tree_element(*id, content))
            .collect();
        (!elements.is_empty()).then(|| TreePath {
            is_library: self.is_root(owners[0], true),
            elements,
        })
    }

    fn is_root(&self, id: DeclarationId, libraries: bool) -> bool {
        self.storage.declaration(id).is_some_and(|declaration| {
            declaration.owner.is_none()
                && self
                    .storage
                    .document(declaration.document)
                    .is_some_and(|document| (document.role != SourceRole::Workspace) == libraries)
        })
    }

    fn tree_element(&self, id: DeclarationId, content: TreeContent) -> Option<TreeElement> {
        if !self.tree_lists(id, content) {
            return None;
        }
        let declaration = self.storage.declaration(id)?;
        let facts = self.storage.declaration_facts(id)?;
        Some(TreeElement {
            identity: self.symbol_id(id)?,
            kind: self.trace_kind(id)?,
            role: self.effective_membership_role(id),
            is_named: self.is_named(id),
            name: self.effective_name(id).map(Into::into),
            short_name: self.effective_short_name(id).map(Into::into),
            types: self
                .settled_targets(id, &[ReferenceKind::FeatureTyping])
                .into_iter()
                .filter_map(|definition| self.symbol_id(definition))
                .collect(),
            is_conjugated: self.port_is_conjugated(id),
            is_reference: facts.modifiers.reference,
            is_message: facts.is_message,
            direction: facts.direction.map(|direction| match direction {
                ParameterDirection::In => FeatureDirection::In,
                ParameterDirection::Out => FeatureDirection::Out,
                ParameterDirection::InOut => FeatureDirection::InOut,
            }),
            location: self.source_location(id)?,
            declaration_range: document_range(
                &self.storage,
                declaration.document,
                &declaration.span,
            )
            .ok()?,
            has_members: self
                .child_declarations(id)
                .iter()
                .any(|member| self.tree_lists(*member, content)),
            is_context: !self.is_chosen(id, self.standing(id)?, content),
        })
    }

    fn is_named(&self, id: DeclarationId) -> bool {
        self.storage
            .declaration(id)
            .is_some_and(|declaration| declaration.name.resolved().is_some())
            || self
                .storage
                .declaration_facts(id)
                .is_some_and(|facts| facts.short_name.resolved().is_some())
    }

    /// Whether `content` covers a declaration.
    fn tree_lists(&self, id: DeclarationId, content: TreeContent) -> bool {
        let Some(standing) = self.standing(id) else {
            return false;
        };
        // `@Safety;` is how an author applies metadata, and who asks for it wants to see that.
        let is_asked_for = || {
            content.kinds.contains(TreeKind::Metadata)
                && self.tree_kind(id) == Some(TreeKind::Metadata)
        };
        if standing == Standing::Support && !content.support && !is_asked_for() {
            return false;
        }
        // What owns a chosen element shows where it is.
        self.is_chosen(id, standing, content)
            || self
                .child_declarations(id)
                .iter()
                .any(|member| self.tree_lists(*member, content))
    }

    /// Whether a declaration is of a kind asked for, or supports one that is.
    fn is_chosen(&self, id: DeclarationId, standing: Standing, content: TreeContent) -> bool {
        let is_wanted = |id| {
            self.tree_kind(id)
                .is_some_and(|kind| content.kinds.contains(kind))
        };
        let supported = || match standing {
            Standing::Declaration => None,
            Standing::Support => self.storage.declaration(id)?.owner,
        };
        content.kinds.is_empty() || is_wanted(id) || supported().is_some_and(is_wanted)
    }

    fn tree_kind(&self, id: DeclarationId) -> Option<TreeKind> {
        TreeKind::of(self.trace_kind(id)?, self.effective_membership_role(id))
    }

    /// What a declaration is for a reader, or `None` for what the language implies and the parts
    /// of an expression, which are nobody's declarations.
    fn standing(&self, id: DeclarationId) -> Option<Standing> {
        use ElementKind as K;
        let (Some(declaration), Some(facts)) = (
            self.storage.declaration(id),
            self.storage.declaration_facts(id),
        ) else {
            return None;
        };
        // `transition first a accept s then b;` owns a succession and parameters nobody wrote,
        // and its row reads its trigger and its effect already.
        let is_part_of_transition = facts.is_transition_succession
            || facts.is_transition_source_parameter
            || facts.is_transition_payload_parameter
            || facts.is_trigger_payload_parameter
            || facts.is_transition_link
            || facts.transition_feature_role.is_some();
        if is_part_of_transition && self.effective_name(id).is_none() {
            return None;
        }
        let supports = match element_kind(declaration.kind) {
            K::ConjugatedPortDefinition | K::FlowEnd | K::MultiplicityRange => return None,
            K::Expression
            | K::BooleanExpression
            | K::LiteralExpression
            | K::LiteralBoolean
            | K::LiteralInteger
            | K::LiteralRational
            | K::LiteralString
            | K::LiteralInfinity
            | K::NullExpression
            | K::MetadataAccessExpression
            | K::Multiplicity
            | K::Feature
                if self.effective_name(id).is_none() =>
            {
                return None
            }
            K::Import | K::Expose | K::Documentation | K::Comment | K::TextualRepresentation => {
                true
            }
            K::SuccessionAsUsage | K::MetadataUsage | K::MetadataFeature => !self.is_named(id),
            // `entry;`, `do;` and `exit;`: a state subaction that says more has another kind.
            K::ActionUsage => matches!(
                declaration.kind,
                DeclarationKind::EntryActionBinding
                    | DeclarationKind::DoActionBinding
                    | DeclarationKind::ExitActionBinding
            ),
            _ => false,
        };
        Some(if supports {
            Standing::Support
        } else {
            Standing::Declaration
        })
    }
}
