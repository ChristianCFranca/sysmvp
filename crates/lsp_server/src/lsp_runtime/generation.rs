use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use base64::Engine as _;
use generator_api::{
    ArtifactLimits, DiagramSemanticReference, DiagramViewKind, GeneratorModelView, QueryLimits,
};
use generator_host::{
    CancellationHandle, GeneratorRuntime, PreparedGenerator, RuntimeLimits, RuntimeOptions,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sysml_query::resolved_slice::{
    ElementKind, PublicationModelDigest, PublishedModel, QueryAnswer, SymbolId, SymbolToken,
    TreeContent,
};

pub(crate) const DIAGRAM_PRESENTATION_METHOD: &str = "sysmvp/diagramPresentation";
pub(crate) const ELEMENT_VIEWS_METHOD: &str = "sysmvp/elementViews";
/// The fork view renderer's frame input: the specification document of one catalog view.
pub(crate) use views::wire::{ViewSpecificationParams, ViewSpecificationResult};
pub(crate) use views::VIEW_SPECIFICATION_METHOD;

const MAX_PLUGIN_BYTES: usize = 16 * 1024 * 1024;
const MAX_PREPARED_MODULES: usize = 8;
const MAX_MODEL_VIEWS: usize = 4;

/// Whether the editor's view catalog lists a default view of each document. Off: a view of a
/// whole file was rarely useful and crowded the Views list, so a model without views opens on
/// Create View's suggestions instead. The default views come back as a view of the element at the
/// cursor (#598); `sysmvp diagram --default` still renders them.
const OFFER_DEFAULT_VIEWS: bool = false;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct GenerateParams {
    pub(crate) generator_base64: String,
    pub(crate) model_uri: String,
    #[serde(default)]
    pub(crate) args: Vec<String>,
    pub(crate) expected_model_digest: Option<String>,
}

impl GenerateParams {
    pub(crate) fn module_bytes(&self) -> Result<Vec<u8>, String> {
        let max_encoded = MAX_PLUGIN_BYTES.saturating_mul(4).saturating_add(2) / 3 + 4;
        if self.generator_base64.len() > max_encoded {
            return Err(format!(
                "encoded generator is {} bytes; LSP module limit is {MAX_PLUGIN_BYTES}",
                self.generator_base64.len()
            ));
        }
        base64::engine::general_purpose::STANDARD
            .decode(&self.generator_base64)
            .map_err(|error| format!("generator is not valid base64: {error}"))
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GeneratedArtifact {
    pub(crate) path: String,
    /// Exact artifact bytes. JSON arrays are intentionally used for this bounded spike transport;
    /// the host does not assume that a general generator artifact is UTF-8.
    pub(crate) content: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GenerationTimings {
    pub(crate) module_prepare_ms: u128,
    pub(crate) guest_execution_us: u128,
    pub(crate) prepared_reused: bool,
    pub(crate) compilation_cache_enabled: bool,
    pub(crate) compilation_cache_hits: usize,
    pub(crate) compilation_cache_misses: usize,
    pub(crate) compilation_cache_error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GenerateResult {
    pub(crate) model_digest: String,
    pub(crate) semantic_status: language_service::dto::SemanticResultStatus,
    pub(crate) generator_digest: String,
    pub(crate) artifacts: Vec<GeneratedArtifact>,
    pub(crate) timings: GenerationTimings,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct StateTransitionViewsParams {
    pub(crate) model_uri: String,
}

pub(crate) type DiagramViewsParams = StateTransitionViewsParams;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DiagramParams {
    pub(crate) model_uri: String,
    /// A handle from `sysmvp/diagramViews` on the same publication.
    pub(crate) handle: String,
    pub(crate) expected_model_digest: Option<String>,
    /// Browser view only: the keys of the rows whose members to load (`metadata.rows[].key` of
    /// an earlier product of the same view). Absent or empty loads the exposed roots' members.
    #[serde(default)]
    pub(crate) expanded: Vec<String>,
}

/// `sysmvp/diagram`: the diagram product of one catalog view, built natively.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagramResult {
    pub(crate) model_digest: String,
    pub(crate) semantic_status: language_service::dto::SemanticResultStatus,
    /// The product exactly as `diagram.json` (see the `diagram_product` crate).
    pub(crate) product_json: String,
    pub(crate) duration_us: u128,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagramViewsResult {
    pub(crate) model_digest: String,
    pub(crate) semantic_status: language_service::dto::SemanticResultStatus,
    pub(crate) views: Vec<DiagramViewChoice>,
    /// Authored views that cannot be drawn, with why.
    pub(crate) nonstandard_views: Vec<NonstandardViewChoice>,
}

/// An authored view that no standard view definition types, so no view kind draws it. It is
/// listed so the editor can say why, rather than leave it out of the picker without a word.
#[derive(Debug, ts_rs::TS, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NonstandardViewChoice {
    pub(crate) reference: DiagramReferenceChoice,
    pub(crate) name: String,
    pub(crate) namespace: Option<String>,
    pub(crate) source: DiagramViewSourceChoice,
    /// The qualified names of the view definitions that type it.
    pub(crate) definitions: Vec<String>,
}

#[derive(Debug, ts_rs::TS, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagramViewChoice {
    pub(crate) handle: String,
    #[ts(type = "import('./diagram-product/ViewKind').ViewKind")]
    pub(crate) kind: DiagramViewKind,
    pub(crate) reference: DiagramReferenceChoice,
    pub(crate) name: String,
    pub(crate) namespace: Option<String>,
    /// The named namespaces that own the view, outermost first, ending with `namespace`: what a
    /// picker groups views by. Empty for a default view.
    pub(crate) namespaces: Vec<DiagramNamespaceChoice>,
    pub(crate) source: DiagramViewSourceChoice,
}

/// A namespace that owns a view: its name and its qualified name, which identifies it.
#[derive(Debug, ts_rs::TS, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagramNamespaceChoice {
    pub(crate) name: String,
    pub(crate) qualified_name: String,
}

#[derive(Debug, ts_rs::TS, Serialize)]
pub(crate) struct DiagramViewSourceChoice {
    pub(crate) uri: String,
    pub(crate) range: DiagramRangeChoice,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub(crate) enum DiagramReferenceChoice {
    QualifiedName {
        document: String,
        qualified_name: String,
        source_domain: String,
    },
    ToolingElementId {
        element_id: String,
        source_domain: String,
    },
    SourceAnchor {
        document: String,
        owner_qualified_name: Option<String>,
        metaclass: String,
        source_domain: String,
        range: DiagramRangeChoice,
    },
    Relationship {
        document: String,
        source_qualified_name: String,
        relationship_kind: String,
        ordinal: u32,
        source_domain: String,
    },
    /// A default view of a workspace document, which the model does not author.
    DefaultView { document: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DiagramRangeChoice {
    start_line: u32,
    start_character: u32,
    end_line: u32,
    end_character: u32,
}

/// The editor selects and draws against one captured immutable publication.
#[derive(Debug, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DiagramPresentationParams {
    /// A project context URI; it need not name an admitted or open source document.
    pub project_uri: String,
    pub selection: Option<DiagramSelection>,
    pub preferred_document_uri: Option<String>,
    #[serde(default)]
    pub expanded: Vec<String>,
    pub known_product: Option<KnownDiagramProduct>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DiagramSelection {
    #[ts(type = "import('./diagram-product/ViewKind').ViewKind")]
    pub kind: DiagramViewKind,
    pub reference: DiagramReferenceChoice,
}

#[derive(Debug, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct KnownDiagramProduct {
    pub model_digest: String,
    pub selection: DiagramSelection,
    pub expanded: Vec<String>,
}

#[derive(Debug, Serialize, ts_rs::TS)]
#[serde(
    tag = "state",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub(crate) enum DiagramPresentationResult {
    Updating {
        semantic_state_version: String,
    },
    Cancelled {
        semantic_state_version: String,
    },
    Failed {
        semantic_state_version: String,
        message: String,
    },
    Unavailable {
        message: String,
    },
    Superseded,
    Unchanged {
        semantic_state_version: String,
    },
    Empty {
        semantic_state_version: String,
        model_digest: String,
        /// Views the model declares but no standard view definition types, so the editor can say
        /// why it draws nothing.
        nonstandard_views: Vec<NonstandardViewChoice>,
    },
    Ready {
        semantic_state_version: String,
        model_digest: String,
        views: Vec<DiagramViewChoice>,
        nonstandard_views: Vec<NonstandardViewChoice>,
        selected_handle: String,
        selection: Box<DiagramSelection>,
        product_json: String,
        expanded: Vec<String>,
        #[ts(type = "number")]
        duration_us: u128,
    },
    /// The selected view exists but could not be drawn. The catalog and the selection travel with
    /// the reason, so the editor names this view instead of keeping another one on screen, and
    /// the reader can pick a different one.
    ViewFailed {
        semantic_state_version: String,
        model_digest: String,
        views: Vec<DiagramViewChoice>,
        nonstandard_views: Vec<NonstandardViewChoice>,
        selected_handle: String,
        selection: Box<DiagramSelection>,
        message: String,
    },
}

/// `sysmvp/elementViews` parameters: the views that draw one element.
#[derive(Debug, Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct ElementViewsParams {
    /// The root of the project, as the Model tree names it.
    pub project_uri: String,
    /// The element, by its symbol token.
    pub token: String,
    /// Look in this view only.
    #[serde(default)]
    #[ts(optional)]
    pub view_handle: Option<String>,
}

/// `sysmvp/elementViews` result, for one model state.
#[derive(Debug, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ElementViewsResult {
    pub model_digest: String,
    /// In the order of the catalog. Empty for an element that is no longer declared.
    pub views: Vec<ElementViewChoice>,
}

#[derive(Debug, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ElementViewChoice {
    pub view: DiagramViewChoice,
    /// The `presentationKey` of each node of its product that stands for the element: one for
    /// each place it has in the view. For a package that the view exposes as `P::*`, and so
    /// does not draw, those of its members.
    pub nodes: Vec<String>,
}

pub(crate) fn diagram_presentation_typescript() -> String {
    use ts_rs::TS;
    let config = ts_rs::Config::new();
    let declarations = [
        DiagramRangeChoice::decl(&config),
        DiagramReferenceChoice::decl(&config),
        DiagramViewSourceChoice::decl(&config),
        DiagramNamespaceChoice::decl(&config),
        DiagramViewChoice::decl(&config),
        NonstandardViewChoice::decl(&config),
        DiagramSelection::decl(&config),
        KnownDiagramProduct::decl(&config),
        DiagramPresentationParams::decl(&config),
        DiagramPresentationResult::decl(&config),
        ElementViewsParams::decl(&config),
        ElementViewsResult::decl(&config),
        ElementViewChoice::decl(&config),
    ];
    let mut output =
        String::from("// Generated from the Rust diagram presentation protocol. Do not edit.\n");
    for declaration in declarations {
        output.push_str(&format!("export {declaration}\n"));
    }
    output.push_str(&format!(
        "export const DIAGRAM_PRESENTATION_METHOD = {} as const;\n",
        serde_json::to_string(DIAGRAM_PRESENTATION_METHOD).expect("method name serializes")
    ));
    output.push_str(&format!(
        "export const ELEMENT_VIEWS_METHOD = {} as const;\n",
        serde_json::to_string(ELEMENT_VIEWS_METHOD).expect("method name serializes")
    ));
    output
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn diagram_source_domain(value: generator_api::DiagramSourceDomain) -> String {
    match value {
        generator_api::DiagramSourceDomain::Workspace => "workspace",
        generator_api::DiagramSourceDomain::StandardLibrary => "standard-library",
        generator_api::DiagramSourceDomain::Library => "library",
        generator_api::DiagramSourceDomain::External => "external",
    }
    .to_owned()
}

/// The named namespaces that own an element, outermost first, from its canonical owner chain.
/// The chain stops at the first owner without a name: the root namespace of a document.
fn owning_namespaces(
    model: &GeneratorModelView,
    owner: Option<&generator_api::ElementSummary>,
) -> Result<Vec<DiagramNamespaceChoice>, String> {
    let mut namespaces = Vec::new();
    let mut next = owner.cloned();
    while let Some(summary) = next {
        let Some(name) = summary.name.clone() else {
            break;
        };
        next = model
            .element(&summary.handle)
            .map_err(|error| error.to_string())?
            .owner;
        namespaces.push(DiagramNamespaceChoice {
            name,
            qualified_name: summary.qualified_name,
        });
    }
    namespaces.reverse();
    Ok(namespaces)
}

fn diagram_reference(value: DiagramSemanticReference) -> DiagramReferenceChoice {
    match value {
        DiagramSemanticReference::Qualified {
            document,
            qualified_name,
            source_domain,
        } => DiagramReferenceChoice::QualifiedName {
            document,
            qualified_name,
            source_domain: diagram_source_domain(source_domain),
        },
        DiagramSemanticReference::ToolingElementId {
            element_id,
            source_domain,
        } => DiagramReferenceChoice::ToolingElementId {
            element_id,
            source_domain: diagram_source_domain(source_domain),
        },
        DiagramSemanticReference::SourceAnchor {
            document,
            owner_qualified_name,
            metaclass,
            source_domain,
            range,
        } => DiagramReferenceChoice::SourceAnchor {
            document,
            owner_qualified_name,
            metaclass: metaclass.as_str().to_owned(),
            source_domain: diagram_source_domain(source_domain),
            range: DiagramRangeChoice {
                start_line: range.start_line,
                start_character: range.start_character,
                end_line: range.end_line,
                end_character: range.end_character,
            },
        },
        DiagramSemanticReference::Relationship {
            document,
            source_qualified_name,
            relationship_kind,
            ordinal,
            source_domain,
        } => DiagramReferenceChoice::Relationship {
            document,
            source_qualified_name,
            relationship_kind: relationship_kind.as_str().to_owned(),
            ordinal,
            source_domain: diagram_source_domain(source_domain),
        },
        DiagramSemanticReference::DefaultView { document } => {
            DiagramReferenceChoice::DefaultView { document }
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StateTransitionViewsResult {
    pub(crate) model_digest: String,
    pub(crate) views: Vec<StateTransitionViewChoice>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StateTransitionViewChoice {
    pub(crate) handle: String,
    pub(crate) semantic_id: String,
    pub(crate) name: String,
    pub(crate) exposed_machine: StateTransitionMachineChoice,
    pub(crate) source: StateTransitionSourceChoice,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StateTransitionMachineChoice {
    pub(crate) semantic_id: String,
    pub(crate) label: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StateTransitionSourceChoice {
    pub(crate) uri: String,
}

pub(crate) struct GeneratorService {
    /// Runs Wasm generators (`sysmvp/generate`). Diagrams and the view catalog do not need it, so a
    /// runtime that fails to start only disables plugin generation.
    runtime: std::result::Result<Arc<GeneratorRuntime>, String>,
    /// Entries are keyed by the digest of the exact core Wasm bytes. `PreparedGenerator` already
    /// belongs to this service's engine, so no path, timestamp, or external identity participates.
    prepared: Mutex<HashMap<String, Arc<PreparedGenerator>>>,
    /// Query handles are scoped to one immutable `GeneratorModelView`. Reusing the adapter for
    /// the same dependency-complete publication identity lets a catalog handle be consumed by a
    /// subsequent generator request without turning handles into a second semantic identity.
    models: Mutex<HashMap<PublicationModelDigest, Arc<GeneratorModelView>>>,
}

/// Whether an `expose` of `view` names the members of `package`, as `expose P::*` does. An edit
/// that exposes the package asks the same of the view.
fn exposes_members(
    publication: &PublishedModel,
    model: &GeneratorModelView,
    view: &DiagramViewChoice,
    package: SymbolId,
) -> bool {
    let Ok(Some(view)) = model.diagram_view_identity(&view.handle) else {
        return false;
    };
    matches!(
        publication.inspection().exposed_elements(view).answer,
        QueryAnswer::Resolved(exposed) if exposed.namespaces.contains(&package)
    )
}

/// The members of `element` when it is a package, and none otherwise.
fn members_of_package(publication: &PublishedModel, element: SymbolId) -> BTreeSet<SymbolId> {
    let tree = publication.tree();
    let is_package = tree
        .path_to(element, TreeContent::EVERYTHING)
        .and_then(|path| path.elements.last().map(|last| last.kind))
        .is_some_and(|kind| matches!(kind, ElementKind::Package | ElementKind::LibraryPackage));
    let members = is_package.then(|| tree.members(element, TreeContent::EVERYTHING));
    members
        .flatten()
        .unwrap_or_default()
        .iter()
        .map(|member| member.identity)
        .collect()
}

impl GeneratorService {
    pub(crate) fn new() -> Self {
        let runtime = GeneratorRuntime::with_options(RuntimeOptions {
            fuel_metering: false,
            compilation_cache: true,
        })
        .map(Arc::new)
        .map_err(|error| format!("the generator runtime is unavailable: {error}"));
        Self {
            runtime,
            prepared: Mutex::new(HashMap::new()),
            models: Mutex::new(HashMap::new()),
        }
    }

    pub(crate) fn diagram(
        &self,
        publication: Arc<PublishedModel>,
        handle: &str,
        expected_model_digest: Option<&str>,
        expanded: &[String],
    ) -> Result<DiagramResult, String> {
        let started = Instant::now();
        // Catalog handles are scoped to the model view that minted them: reuse the cached one.
        let model = self.model_for(publication)?;
        let model_digest = model.model_digest();
        if let Some(expected) = expected_model_digest {
            if expected != model_digest {
                return Err("the semantic publication changed while selecting a view; choose the view again".to_owned());
            }
        }
        Self::diagram_for(&model, handle, expanded, started)
    }

    fn diagram_for(
        model: &GeneratorModelView,
        handle: &str,
        expanded: &[String],
        started: Instant,
    ) -> Result<DiagramResult, String> {
        let model_digest = model.model_digest();
        let projection = model
            .diagram_view_expanding(handle, expanded)
            .map_err(|error| error.to_string())?;
        let product = diagram_product::diagram_product_json_compact(&projection)?;
        Ok(DiagramResult {
            model_digest,
            semantic_status: language_service::dto::SemanticResultStatus::from_publication(
                model.publication_completeness(),
            ),
            product_json: String::from_utf8(product).expect("serde_json writes UTF-8"),
            duration_us: started.elapsed().as_micros(),
        })
    }

    pub(crate) fn view_specification(
        &self,
        publication: Arc<PublishedModel>,
        handle: &str,
        expected_model_digest: &str,
    ) -> Result<ViewSpecificationResult, String> {
        let model = self.model_for(Arc::clone(&publication))?;
        let model_digest = model.model_digest();
        if expected_model_digest != model_digest {
            return Err(
                "the semantic publication changed while selecting a view; choose the view again"
                    .to_owned(),
            );
        }
        let view = model
            .diagram_view_identity(handle)
            .map_err(|error| error.to_string())?;
        let (specification, error) = match view {
            None => (None, None),
            Some(view) => match views::view_specification(&publication, view) {
                Ok(document) => (Some(document), None),
                Err(error) => (None, Some(error.to_string())),
            },
        };
        Ok(ViewSpecificationResult {
            model_digest,
            specification,
            error,
        })
    }

    pub(super) fn model_for(
        &self,
        publication: Arc<PublishedModel>,
    ) -> Result<Arc<GeneratorModelView>, String> {
        let publication_identity = publication.publication().model_digest();
        {
            let models = self
                .models
                .lock()
                .map_err(|_| "generator model cache is unavailable".to_owned())?;
            if let Some(model) = models.get(&publication_identity) {
                return Ok(Arc::clone(model));
            }
        }

        // Building the boundary adapter walks the publication. Keep that work outside the cache
        // lock so unrelated generation requests can continue using already-prepared views.
        let model = Arc::new(
            GeneratorModelView::new(
                Arc::clone(&publication),
                publication_identity.to_string(),
                env!("CARGO_PKG_VERSION"),
                QueryLimits::default(),
            )
            .map_err(|error| error.to_string())?,
        );
        // A catalog handle is valid only on the model view that minted it, and this cache may
        // evict and rebuild the view of a publication that is still current. Handles are
        // deterministic per publication, so minting both catalogs on every view keeps a handle
        // from `sysmvp/diagramViews` or `sysmvp/stateTransitionViews` valid for the whole
        // publication. A catalog that cannot be listed mints nothing and reports its error when
        // requested.
        let _ = model.diagram_views();
        let _ = model.state_transition_views();
        let mut models = self
            .models
            .lock()
            .map_err(|_| "generator model cache is unavailable".to_owned())?;
        if let Some(existing) = models.get(&publication_identity) {
            return Ok(Arc::clone(existing));
        }
        if models.len() >= MAX_MODEL_VIEWS {
            evict_one(&mut models);
        }
        models.insert(publication_identity, Arc::clone(&model));
        Ok(model)
    }

    pub(crate) fn generate(
        &self,
        module_bytes: &[u8],
        publication: Arc<PublishedModel>,
        args: &[String],
        expected_model_digest: Option<&str>,
    ) -> Result<GenerateResult, String> {
        if module_bytes.len() > MAX_PLUGIN_BYTES {
            return Err(format!(
                "generator is {} bytes; LSP limit is {MAX_PLUGIN_BYTES}",
                module_bytes.len()
            ));
        }
        let runtime = self.runtime.as_ref().map_err(Clone::clone)?;
        let digest = format!("sha256:{}", lower_hex(&Sha256::digest(module_bytes)));
        let prepare_started = Instant::now();
        let cached = {
            let cache = self
                .prepared
                .lock()
                .map_err(|_| "generator preparation cache is unavailable".to_owned())?;
            cache.get(&digest).cloned()
        };
        let (prepared, prepared_reused) = if let Some(prepared) = cached {
            (prepared, true)
        } else {
            // Wasmtime preparation can compile the module. Do not serialize that work behind the
            // cache mutex; after construction, recheck in case another request won the race.
            let candidate = Arc::new(
                runtime
                    .prepare(module_bytes)
                    .map_err(|error| error.to_string())?,
            );
            let mut cache = self
                .prepared
                .lock()
                .map_err(|_| "generator preparation cache is unavailable".to_owned())?;
            if let Some(existing) = cache.get(&digest) {
                (Arc::clone(existing), true)
            } else {
                if cache.len() >= MAX_PREPARED_MODULES {
                    evict_one(&mut cache);
                }
                cache.insert(digest.clone(), Arc::clone(&candidate));
                (candidate, false)
            }
        };
        let module_prepare_ms = prepare_started.elapsed().as_millis();
        let model = self.model_for(publication)?;
        let model_digest = model.model_digest();
        if let Some(expected) = expected_model_digest {
            if expected != model_digest {
                return Err("the semantic publication changed while selecting a view; choose the view again".to_owned());
            }
        }
        let execution = runtime
            .execute_prepared(
                &prepared,
                model,
                args,
                RuntimeLimits {
                    memory_bytes: 256 * 1024 * 1024,
                    fuel: None,
                    wall_time: Some(Duration::from_secs(30)),
                },
                ArtifactLimits {
                    max_files: 16,
                    max_file_bytes: 16 * 1024 * 1024,
                    max_total_bytes: 16 * 1024 * 1024,
                },
                CancellationHandle::new(),
            )
            .map_err(|error| error.to_string())?;
        Ok(GenerateResult {
            model_digest,
            semantic_status: language_service::dto::SemanticResultStatus::from_publication(
                execution.publication_completeness,
            ),
            generator_digest: execution.generator_digest,
            artifacts: execution
                .artifacts
                .entries()
                .map(|(path, content)| GeneratedArtifact {
                    path: path.to_string(),
                    content: content.to_vec(),
                })
                .collect(),
            timings: GenerationTimings {
                module_prepare_ms,
                guest_execution_us: execution.duration.as_micros(),
                prepared_reused,
                compilation_cache_enabled: runtime.compilation_cache_enabled(),
                compilation_cache_hits: runtime.compilation_cache_hits(),
                compilation_cache_misses: runtime.compilation_cache_misses(),
                compilation_cache_error: runtime.compilation_cache_error().map(str::to_owned),
            },
        })
    }

    pub(crate) fn state_transition_views(
        &self,
        publication: Arc<PublishedModel>,
    ) -> Result<StateTransitionViewsResult, String> {
        let model = self.model_for(publication)?;
        let views = model
            .state_transition_views()
            .map_err(|error| error.to_string())?
            .into_iter()
            .map(|view| StateTransitionViewChoice {
                handle: view.handle,
                semantic_id: view.semantic_id,
                name: view.name,
                exposed_machine: StateTransitionMachineChoice {
                    semantic_id: view.exposed_machine.semantic_id,
                    label: view.exposed_machine.label,
                },
                source: StateTransitionSourceChoice {
                    uri: view.source.uri,
                },
            })
            .collect();
        Ok(StateTransitionViewsResult {
            model_digest: model.model_digest(),
            views,
        })
    }

    pub(crate) fn presentation(
        &self,
        publication: Arc<PublishedModel>,
        params: &DiagramPresentationParams,
        version: String,
    ) -> Result<DiagramPresentationResult, String> {
        let started = Instant::now();
        let model = self.model_for(publication)?;
        let catalog = Self::diagram_views_for(&model)?;
        let selected = params
            .selection
            .as_ref()
            .and_then(|selection| {
                catalog.views.iter().find(|view| {
                    view.kind == selection.kind && view.reference == selection.reference
                })
            })
            .or_else(|| {
                params
                    .preferred_document_uri
                    .as_ref()
                    .and_then(|uri| catalog.views.iter().find(|view| &view.source.uri == uri))
            })
            .or_else(|| catalog.views.first());
        let Some(view) = selected else {
            return Ok(DiagramPresentationResult::Empty {
                semantic_state_version: version,
                model_digest: catalog.model_digest,
                nonstandard_views: catalog.nonstandard_views,
            });
        };
        let selection = DiagramSelection {
            kind: view.kind,
            reference: view.reference.clone(),
        };
        let expanded = if params.selection.as_ref() == Some(&selection) {
            params.expanded.as_slice()
        } else {
            &[]
        };
        // Fallback also changes the client's selection/expansion state. Deliver that state
        // explicitly even if its retained frame happens to depict the fallback view already.
        if params.selection.as_ref() == Some(&selection)
            && params.known_product.as_ref().is_some_and(|known| {
                known.model_digest == catalog.model_digest
                    && known.selection == selection
                    && known.expanded == expanded
            })
        {
            return Ok(DiagramPresentationResult::Unchanged {
                semantic_state_version: version,
            });
        }
        let selected_handle = view.handle.clone();
        let artifact = Self::diagram_for(&model, &selected_handle, expanded, started);
        Ok(Self::presented(
            artifact,
            version,
            catalog,
            selected_handle,
            selection,
            expanded,
        ))
    }

    /// The answer for the selected view: its product, or why it could not be drawn.
    fn presented(
        artifact: Result<DiagramResult, String>,
        semantic_state_version: String,
        catalog: DiagramViewsResult,
        selected_handle: String,
        selection: DiagramSelection,
        expanded: &[String],
    ) -> DiagramPresentationResult {
        match artifact {
            Ok(artifact) => DiagramPresentationResult::Ready {
                semantic_state_version,
                model_digest: catalog.model_digest,
                views: catalog.views,
                nonstandard_views: catalog.nonstandard_views,
                selected_handle,
                selection: Box::new(selection),
                product_json: artifact.product_json,
                expanded: expanded.to_vec(),
                duration_us: artifact.duration_us,
            },
            Err(message) => DiagramPresentationResult::ViewFailed {
                semantic_state_version,
                model_digest: catalog.model_digest,
                views: catalog.views,
                nonstandard_views: catalog.nonstandard_views,
                selected_handle,
                selection: Box::new(selection),
                message,
            },
        }
    }

    pub(crate) fn diagram_views(
        &self,
        publication: Arc<PublishedModel>,
    ) -> Result<DiagramViewsResult, String> {
        let model = self.model_for(publication)?;
        Self::diagram_views_for(&model)
    }

    /// The views that draw the element `token` names, each with its nodes. A view that cannot be
    /// projected draws nothing, and leaves the others their answer.
    pub(crate) fn element_views(
        &self,
        publication: Arc<PublishedModel>,
        params: &ElementViewsParams,
    ) -> Result<ElementViewsResult, String> {
        let token = SymbolToken::from_encoded(params.token.as_str());
        let element = publication.resolve_token(&token);
        let members = element.map_or_else(BTreeSet::new, |element| {
            members_of_package(&publication, element)
        });
        let model = self.model_for(Arc::clone(&publication))?;
        let catalog = Self::diagram_views_for(&model)?;
        let wanted = |view: &DiagramViewChoice| {
            params
                .view_handle
                .as_ref()
                .is_none_or(|handle| *handle == view.handle)
        };
        let views = element.map_or_else(Vec::new, |element| {
            catalog
                .views
                .into_iter()
                .filter(wanted)
                .filter_map(|view| {
                    let drawn = model.diagram_nodes(&view.handle).unwrap_or_default();
                    let keys = |stands_for: &dyn Fn(&[SymbolId]) -> bool| -> Vec<String> {
                        drawn
                            .iter()
                            .filter(|node| stands_for(&node.path))
                            .map(|node| node.presentation_key.clone())
                            .collect()
                    };
                    let mut nodes = keys(&|path| path.last() == Some(&element));
                    if nodes.is_empty() && exposes_members(&publication, &model, &view, element) {
                        nodes = keys(&|path| matches!(path, [member] if members.contains(member)));
                    }
                    (!nodes.is_empty()).then_some(ElementViewChoice { view, nodes })
                })
                .collect()
        });
        Ok(ElementViewsResult {
            model_digest: catalog.model_digest,
            views,
        })
    }

    fn diagram_views_for(model: &GeneratorModelView) -> Result<DiagramViewsResult, String> {
        // Authored views first, so a document that authors one opens on it; then the default
        // views, when the editor offers them beside them.
        let mut catalog = model.diagram_views().map_err(|error| error.to_string())?;
        if OFFER_DEFAULT_VIEWS {
            catalog.extend(
                model
                    .default_diagram_views()
                    .map_err(|error| error.to_string())?,
            );
        }
        let views = catalog
            .into_iter()
            .map(|view| {
                // A default view has no element: no owner, and the source its summary spans.
                if let DiagramSemanticReference::DefaultView { .. } = view.reference {
                    let range = view.source.range;
                    return Ok(DiagramViewChoice {
                        handle: view.handle,
                        kind: view.kind,
                        reference: diagram_reference(view.reference),
                        name: view.name,
                        namespace: None,
                        namespaces: Vec::new(),
                        source: DiagramViewSourceChoice {
                            uri: view.source.uri,
                            range: DiagramRangeChoice {
                                start_line: range.start_line,
                                start_character: range.start_character,
                                end_line: range.end_line,
                                end_character: range.end_character,
                            },
                        },
                    });
                }
                // Use the canonical owner and declaration span; never split a rendered name
                // to rediscover namespace ownership in the editor.
                let detail = model
                    .element(&view.handle)
                    .map_err(|error| error.to_string())?;
                let namespaces = owning_namespaces(model, detail.owner.as_ref())?;
                Ok(DiagramViewChoice {
                    handle: view.handle,
                    kind: view.kind,
                    reference: diagram_reference(view.reference),
                    name: view.name,
                    namespace: detail.owner.map(|owner| owner.qualified_name),
                    namespaces,
                    source: DiagramViewSourceChoice {
                        uri: detail.source_uri,
                        range: DiagramRangeChoice {
                            start_line: detail.source_range.start_line,
                            start_character: detail.source_range.start_character,
                            end_line: detail.source_range.end_line,
                            end_character: detail.source_range.end_character,
                        },
                    },
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        let nonstandard_views = model
            .nonstandard_diagram_views()
            // Informational only: a failure here must not stop presenting the drawable views.
            .unwrap_or_else(|error| {
                tracing::warn!("views that cannot be drawn are not listed: {error}");
                Vec::new()
            })
            .into_iter()
            .map(|view| NonstandardViewChoice {
                reference: diagram_reference(view.reference),
                name: view.name,
                namespace: view.namespace,
                source: DiagramViewSourceChoice {
                    uri: view.source.uri,
                    range: DiagramRangeChoice {
                        start_line: view.source.range.start_line,
                        start_character: view.source.range.start_character,
                        end_line: view.source.range.end_line,
                        end_character: view.source.range.end_character,
                    },
                },
                definitions: view.definitions,
            })
            .collect();
        Ok(DiagramViewsResult {
            model_digest: model.model_digest(),
            semantic_status: language_service::dto::SemanticResultStatus::from_publication(
                model.publication_completeness(),
            ),
            views,
            nonstandard_views,
        })
    }
}

/// Remove one exact-identity entry without turning a capacity miss into a full-cache flush.
/// Lexicographic selection keeps eviction deterministic; cache contents never affect semantics.
fn evict_one<K: Clone + Eq + std::hash::Hash + Ord, V>(cache: &mut HashMap<K, V>) {
    if let Some(key) = cache.keys().min().cloned() {
        cache.remove(&key);
    }
}

/// Lowercase hexadecimal of a digest; sha2 0.11 digests no longer implement `LowerHex`.
fn lower_hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut text = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(text, "{byte:02x}");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use sysml_query::source::{SourceKind, SourceService};
    use sysmvp_generator_protocol::COMPATIBILITY_TOKEN;

    #[test]
    fn bounded_cache_evicts_one_deterministic_entry() {
        let mut cache = HashMap::from([
            ("b".to_owned(), 2),
            ("a".to_owned(), 1),
            ("c".to_owned(), 3),
        ]);
        evict_one(&mut cache);
        assert_eq!(cache.len(), 2);
        assert!(!cache.contains_key("a"));
        assert_eq!(cache.get("b"), Some(&2));
        assert_eq!(cache.get("c"), Some(&3));
    }

    fn publication() -> Arc<PublishedModel> {
        sysml_query::Services::new()
            .publication
            .publish(
                &[SourceService::new()
                    .admit(
                        "file:///lsp-generator-tests/model.sysml",
                        "package P { part def Widget; }\n",
                        SourceKind::Workspace,
                    )
                    .expect("uri")],
                [],
            )
            .expect("published model")
    }

    fn state_transition_publication() -> Arc<PublishedModel> {
        let source = SourceService::new();
        let standard = source
            .admit(
                "file:///lsp-generator-tests/standard.sysml",
                "standard library package StandardViewDefinitions { view def StateTransitionView; }\n",
                SourceKind::StandardLibrary,
            )
            .expect("standard uri");
        let workspace = source
            .admit(
                "file:///lsp-generator-tests/views.sysml",
                "package P {\n\
             \tprivate import StandardViewDefinitions::*;\n\
             \tstate def Machine { entry; then ready; state ready; final done; transition finish first ready then done; }\n\
             \tview lifecycle : StateTransitionView { expose Machine; }\n\
             }\n",
                SourceKind::Workspace,
            )
            .expect("workspace uri");
        sysml_query::Services::new()
            .publication
            .publish(&[standard, workspace], [])
            .expect("published state-transition model")
    }

    #[test]
    fn a_view_that_cannot_be_drawn_is_named_with_the_catalog() {
        let model = GeneratorService::new()
            .model_for(state_transition_publication())
            .expect("model view");
        let catalog = GeneratorService::diagram_views_for(&model).expect("catalog");
        let view = catalog
            .views
            .iter()
            .find(|view| view.name == "lifecycle")
            .expect("authored view");
        let selection = DiagramSelection {
            kind: view.kind,
            reference: view.reference.clone(),
        };
        let (handle, listed) = (view.handle.clone(), catalog.views.len());
        let answer = GeneratorService::presented(
            Err("the reason".to_owned()),
            "7".to_owned(),
            catalog,
            handle.clone(),
            selection.clone(),
            &[],
        );
        let DiagramPresentationResult::ViewFailed {
            views,
            selected_handle,
            selection: selected,
            message,
            ..
        } = answer
        else {
            panic!("a typed view failure");
        };
        assert_eq!(views.len(), listed);
        assert_eq!(selected_handle, handle);
        assert_eq!(*selected, selection);
        assert_eq!(message, "the reason");
    }

    fn empty_generator(name: &str) -> Vec<u8> {
        let packed_result = 2_u64 << 32 | 1024;
        wat::parse_str(format!(
            r#"(module ${name}
              (import "sysmvp" "query" (func $query (param i32 i32 i32 i32 i32) (result i64)))
              (import "sysmvp" "diagnostic" (func $diagnostic (param i32 i32 i32 i32 i32)))
              (memory (export "memory") 1)
              (data (i32.const 1024) "\00\00")
              (func (export "sysmvp_abi_version") (result i64) (i64.const {COMPATIBILITY_TOKEN}))
              (func (export "sysmvp_alloc") (param i32) (result i32) (i32.const 2048))
              (func (export "sysmvp_generate") (param i32 i32) (result i64)
                (i64.const {packed_result})))"#
        ))
        .expect("valid guest")
    }

    #[test]
    fn reuses_prepared_module_without_changing_results() {
        let service = GeneratorService::new();
        let module = empty_generator("same");
        let cold = service
            .generate(&module, publication(), &[], None)
            .expect("cold generation");
        let warm = service
            .generate(&module, publication(), &[], None)
            .expect("warm generation");
        assert!(!cold.timings.prepared_reused);
        assert!(warm.timings.prepared_reused);
        assert!(warm.timings.compilation_cache_enabled);
        assert_eq!(cold.model_digest, warm.model_digest);
        assert_eq!(cold.generator_digest, warm.generator_digest);
        assert_eq!(cold.artifacts.len(), warm.artifacts.len());

        let stale = service
            .generate(&module, publication(), &[], Some("blake3:stale"))
            .expect_err("stale catalog selection must not execute");
        assert!(stale.contains("publication changed"));

        let changed = service
            .generate(&empty_generator("changed"), publication(), &[], None)
            .expect("changed generation");
        assert!(!changed.timings.prepared_reused);
        assert_ne!(changed.generator_digest, warm.generator_digest);
        assert_eq!(changed.model_digest, warm.model_digest);
        assert_eq!(changed.artifacts.len(), warm.artifacts.len());
    }

    #[test]
    fn catalog_handle_yields_the_view_specification_of_the_same_publication() {
        let service = GeneratorService::new();
        let publication = state_transition_publication();
        let catalog = service
            .diagram_views(Arc::clone(&publication))
            .expect("diagram catalog");
        let view = &catalog.views[0];
        let result = service
            .view_specification(
                Arc::clone(&publication),
                &view.handle,
                &catalog.model_digest,
            )
            .expect("a catalog handle names a view usage");
        assert_eq!(result.model_digest, catalog.model_digest);
        assert_eq!(result.error, None);
        let specification = result.specification.expect("an authored view has one");
        assert_eq!(specification.view.name.as_deref(), Some("lifecycle"));
        assert_eq!(specification.exposures.len(), 1);
        assert_eq!(specification.selection.exposed, 1);

        let stale = service.view_specification(publication, &view.handle, "stale-digest");
        assert!(
            stale.is_err(),
            "a specification never pairs with another publication"
        );
    }

    #[test]
    fn catalog_handle_yields_the_native_diagram_product_on_the_same_publication() {
        let service = GeneratorService::new();
        let publication = state_transition_publication();
        let catalog = service
            .diagram_views(Arc::clone(&publication))
            .expect("diagram catalog");
        // The authored view alone: the editor offers no default views (`OFFER_DEFAULT_VIEWS`).
        let [view] = catalog.views.as_slice() else {
            panic!(
                "expected only the state-transition view, got {}",
                catalog.views.len()
            );
        };
        assert_eq!(view.kind, DiagramViewKind::StateTransitionView);
        assert!(!catalog
            .views
            .iter()
            .any(|view| matches!(view.reference, DiagramReferenceChoice::DefaultView { .. })));

        let diagram = service
            .diagram(
                Arc::clone(&publication),
                &view.handle,
                Some(&catalog.model_digest),
                &[],
            )
            .expect("a catalog handle stays valid for the diagram request");
        let product: serde_json::Value =
            serde_json::from_str(&diagram.product_json).expect("diagram JSON product");
        assert_eq!(diagram.model_digest, catalog.model_digest);
        assert_eq!(product["modelDigest"], catalog.model_digest);
        assert_eq!(product["selectedView"]["kind"], "state-transition-view");
        let selected_reference = product["selectedView"]["reference"]
            .as_u64()
            .expect("selected reference index") as usize;
        assert_eq!(
            product["references"][selected_reference]["kind"],
            "qualified-name"
        );
        assert!(product["projection"]["nodes"]
            .as_array()
            .is_some_and(|nodes| !nodes.is_empty()));

        let stale = service
            .diagram(publication, &view.handle, Some("blake3:stale"), &[])
            .expect_err("a stale catalog selection must not project");
        assert!(stale.contains("publication changed"));
    }

    #[test]
    fn a_catalog_handle_survives_eviction_of_its_model_view() {
        let service = GeneratorService::new();
        let publication = state_transition_publication();
        let catalog = service
            .diagram_views(Arc::clone(&publication))
            .expect("diagram catalog");
        let handle = catalog.views[0].handle.clone();
        // Evict the view the handle came from. `evict_one` takes the smallest digest, so whether
        // other publications push this one out depends on digest values (which move with every
        // semantic contract version); remove it directly so the test does not depend on them.
        service
            .models
            .lock()
            .unwrap()
            .remove(&publication.publication().model_digest());
        let cached = service.models.lock().unwrap();
        assert!(
            !cached.contains_key(&publication.publication().model_digest()),
            "the handle's model view was evicted"
        );
        drop(cached);

        let diagram = service
            .diagram(publication, &handle, Some(&catalog.model_digest), &[])
            .expect("the handle stays valid for its still-current publication");
        assert_eq!(diagram.model_digest, catalog.model_digest);
    }

    #[test]
    fn catalog_lsp_dto_uses_camel_case_at_every_level() {
        let value = serde_json::to_value(StateTransitionViewsResult {
            model_digest: "blake3:model".to_owned(),
            views: vec![StateTransitionViewChoice {
                handle: "view:one".to_owned(),
                semantic_id: "semantic:one".to_owned(),
                name: "operations".to_owned(),
                exposed_machine: StateTransitionMachineChoice {
                    semantic_id: "machine:one".to_owned(),
                    label: "Operations".to_owned(),
                },
                source: StateTransitionSourceChoice {
                    uri: "file:///workspace/model.sysml".to_owned(),
                },
            }],
        })
        .expect("catalog JSON");
        assert_eq!(value["modelDigest"], "blake3:model");
        assert_eq!(value["views"][0]["semanticId"], "semantic:one");
        assert_eq!(
            value["views"][0]["exposedMachine"]["semanticId"],
            "machine:one"
        );
        assert_eq!(
            value["views"][0]["source"]["uri"],
            "file:///workspace/model.sysml"
        );
        assert!(value["views"][0].get("semantic_id").is_none());
        assert!(value["views"][0].get("exposed_machine").is_none());
    }
}
