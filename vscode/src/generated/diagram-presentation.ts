// Generated from the Rust diagram presentation protocol. Do not edit.
export type DiagramRangeChoice = { startLine: number, startCharacter: number, endLine: number, endCharacter: number, };
export type DiagramReferenceChoice = { "kind": "qualified-name", document: string, qualifiedName: string, sourceDomain: string, } | { "kind": "tooling-element-id", elementId: string, sourceDomain: string, } | { "kind": "source-anchor", document: string, ownerQualifiedName: string | null, metaclass: string, sourceDomain: string, range: DiagramRangeChoice, } | { "kind": "relationship", document: string, sourceQualifiedName: string, relationshipKind: string, ordinal: number, sourceDomain: string, } | { "kind": "default-view", document: string, };
export type DiagramViewSourceChoice = { uri: string, range: DiagramRangeChoice, };
export type DiagramNamespaceChoice = { name: string, qualifiedName: string, };
export type DiagramViewChoice = { handle: string, kind: import('./diagram-product/ViewKind').ViewKind, reference: DiagramReferenceChoice, name: string, namespace: string | null,
/**
 * The named namespaces that own the view, outermost first, ending with `namespace`: what a
 * picker groups views by. Empty for a default view.
 */
namespaces: Array<DiagramNamespaceChoice>, source: DiagramViewSourceChoice, };
export type NonstandardViewChoice = { reference: DiagramReferenceChoice, name: string, namespace: string | null, source: DiagramViewSourceChoice,
/**
 * The qualified names of the view definitions that type it.
 */
definitions: Array<string>, };
export type DiagramSelection = { kind: import('./diagram-product/ViewKind').ViewKind, reference: DiagramReferenceChoice, };
export type KnownDiagramProduct = { modelDigest: string, selection: DiagramSelection, expanded: Array<string>, };
export type DiagramPresentationParams = {
/**
 * A project context URI; it need not name an admitted or open source document.
 */
projectUri: string, selection: DiagramSelection | null, preferredDocumentUri: string | null, expanded: Array<string>, knownProduct: KnownDiagramProduct | null, };
export type DiagramPresentationResult = { "state": "updating", semanticStateVersion: string, } | { "state": "cancelled", semanticStateVersion: string, } | { "state": "failed", semanticStateVersion: string, message: string, } | { "state": "unavailable", message: string, } | { "state": "superseded" } | { "state": "unchanged", semanticStateVersion: string, } | { "state": "empty", semanticStateVersion: string, modelDigest: string,
/**
 * Views the model declares but no standard view definition types, so the editor can say
 * why it draws nothing.
 */
nonstandardViews: Array<NonstandardViewChoice>, } | { "state": "ready", semanticStateVersion: string, modelDigest: string, views: Array<DiagramViewChoice>, nonstandardViews: Array<NonstandardViewChoice>, selectedHandle: string, selection: DiagramSelection, productJson: string, expanded: Array<string>, durationUs: number, } | { "state": "view-failed", semanticStateVersion: string, modelDigest: string, views: Array<DiagramViewChoice>, nonstandardViews: Array<NonstandardViewChoice>, selectedHandle: string, selection: DiagramSelection, message: string, };
export type ElementViewsParams = {
/**
 * The root of the project, as the Model tree names it.
 */
projectUri: string,
/**
 * The element, by its symbol token.
 */
token: string,
/**
 * Look in this view only.
 */
viewHandle?: string, };
export type ElementViewsResult = { modelDigest: string,
/**
 * In the order of the catalog. Empty for an element that is no longer declared.
 */
views: Array<ElementViewChoice>, };
export type ElementViewChoice = { view: DiagramViewChoice,
/**
 * The `presentationKey` of each node of its product that stands for the element: one for
 * each place it has in the view. For a package that the view exposes as `P::*`, and so
 * does not draw, those of its members.
 */
nodes: Array<string>, };
export const DIAGRAM_PRESENTATION_METHOD = "sysmvp/diagramPresentation" as const;
export const ELEMENT_VIEWS_METHOD = "sysmvp/elementViews" as const;
