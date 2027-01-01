//! What each namespace declares: see [`crate::tree_query`].

use source_identity::SourceRole;
use sysml_contract::ElementKind;

use crate::lower::facts::ParameterDirection;
use crate::model::element_kind::element_kind;
use crate::model::resolver::SemanticModel;
use crate::model::span::document_range;
use crate::model::{DeclarationId, ReferenceKind};
use crate::tree_query::{TreeContent, TreeElement, TreePath};
use crate::{FeatureDirection, SymbolId, TextPosition};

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

    /// Whether `content` covers a declaration. What the language implies and the parts of an
    /// expression are nobody's declarations.
    fn tree_lists(&self, id: DeclarationId, content: TreeContent) -> bool {
        use ElementKind as K;
        let Some(declaration) = self.storage.declaration(id) else {
            return false;
        };
        // `transition first a then b;` owns a succession and parameters nobody wrote.
        let is_implied = self.effective_name(id).is_none()
            && declaration
                .owner
                .and_then(|owner| self.storage.declaration(owner))
                .is_some_and(|owner| {
                    owner.document == declaration.document && owner.span == declaration.span
                });
        if is_implied {
            return false;
        }
        let supports = match element_kind(declaration.kind) {
            K::ConjugatedPortDefinition | K::FlowEnd | K::MultiplicityRange => return false,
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
                return false
            }
            K::Import | K::Expose | K::Documentation | K::Comment | K::TextualRepresentation => {
                true
            }
            K::SuccessionAsUsage | K::MetadataUsage | K::MetadataFeature => !self.is_named(id),
            K::ActionUsage => {
                self.effective_name(id).is_none() && self.child_declarations(id).is_empty()
            }
            _ => false,
        };
        !supports || content == TreeContent::Everything
    }
}
