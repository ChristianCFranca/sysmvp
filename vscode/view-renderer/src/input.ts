// The renderer's input: the canonical diagram product of one view and, for an authored view,
// its specification document. Both are generated wire contracts; this module only checks that
// what arrived is the version it was written against.
import type { DiagramProduct } from "../../src/generated/diagram-product/DiagramProduct.ts";
import type { ViewSpecificationDocument } from "../../src/generated/view-specification/ViewSpecificationDocument.ts";
import { DIAGRAM_PRODUCT_SCHEMA_VERSION } from "../../src/generated/diagram-product/schemaVersion.ts";
import { VIEW_SPECIFICATION_SCHEMA_VERSION } from "../../src/generated/view-specification/schemaVersion.ts";

export type { DiagramProduct, ViewSpecificationDocument };
export type Projection = DiagramProduct["projection"];
export type ViewKind = Projection["kind"];
export type ProductNode = Projection["nodes"][number];
export type ProductEdge = Projection["edges"][number];

export interface ViewInput {
  product: DiagramProduct;
  /** Absent for a default view, which no view usage declares, or when `specificationError` says why. */
  specification: ViewSpecificationDocument | null;
  specificationError?: string | null;
}

export class ViewInputError extends Error {}

/** Accepts a parsed `sysmvp diagram --format view-input` document or the editor's equivalent. */
export function parseViewInput(value: unknown): ViewInput {
  if (typeof value !== "object" || value === null) throw new ViewInputError("The view input is not an object.");
  const input = value as Partial<ViewInput>;
  const product = input.product;
  if (!product || typeof product !== "object") throw new ViewInputError("The view input has no diagram product.");
  if (product.schemaVersion !== DIAGRAM_PRODUCT_SCHEMA_VERSION) {
    throw new ViewInputError(`Diagram product schema ${String(product.schemaVersion)} is not the supported ${DIAGRAM_PRODUCT_SCHEMA_VERSION}.`);
  }
  const specification = input.specification ?? null;
  if (specification !== null && specification.schemaVersion !== VIEW_SPECIFICATION_SCHEMA_VERSION) {
    throw new ViewInputError(`View specification schema ${String(specification.schemaVersion)} is not the supported ${VIEW_SPECIFICATION_SCHEMA_VERSION}.`);
  }
  return { product, specification, specificationError: input.specificationError ?? null };
}

/** Where a product node is declared, for navigation. */
export function nodeSource(product: DiagramProduct, nodeIndex: number): { uri: string; range: [number, number, number, number] } | undefined {
  const node = product.projection.nodes[nodeIndex];
  if (!node) return undefined;
  const source = product.sources[node.source];
  const document = source ? product.documents[source.document] : undefined;
  if (!source || !document) return undefined;
  return { uri: document.uri, range: source.range };
}
