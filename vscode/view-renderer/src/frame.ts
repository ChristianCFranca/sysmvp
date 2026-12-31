// The «view» frame: the view's name and definition in the tab, and under it what the view
// specification says it exposes, filters and renders. Every fact comes from the specification
// document or the product; this module only words them. The `expose`, `filter` and `render` lines
// are the textual notation the frame carries (SysML 8.2.3.26), so they read back as SysML.
import type { ElementLabel } from "../../src/generated/view-specification/ElementLabel.ts";
import type { ExposureSpec } from "../../src/generated/view-specification/ExposureSpec.ts";
import type { FilterOperand } from "../../src/generated/view-specification/FilterOperand.ts";
import type { FilterPredicate } from "../../src/generated/view-specification/FilterPredicate.ts";
import type { FilterSpec } from "../../src/generated/view-specification/FilterSpec.ts";
import type { FilterTarget } from "../../src/generated/view-specification/FilterTarget.ts";
import type { ExposureObstacle } from "../../src/generated/view-specification/ExposureObstacle.ts";
import type { ViewInput } from "./input.ts";
import { run, type SceneFrame, type TextLine } from "./scene.ts";

const VIEW_DEFINITION_LABELS: Record<string, string> = {
  "general-view": "GeneralView",
  "interconnection-view": "InterconnectionView",
  "action-flow-view": "ActionFlowView",
  "state-transition-view": "StateTransitionView",
  "sequence-view": "SequenceView",
  "browser-view": "BrowserView",
  "grid-view": "GridView",
  "geometry-view": "GeometryView",
};

/** The name an author writes for an element: its name, else its short name. */
export function labelName(label: ElementLabel): string {
  return label.name ?? (label.shortName ? `<${label.shortName}>` : "(anonymous)");
}

/** The element's path relative to `context`: the qualified name without the segments both share. */
export function relativeName(label: ElementLabel, context: ElementLabel | undefined): string {
  const qualified = label.qualifiedName;
  if (!qualified) return labelName(label);
  const segments = qualified.split("::");
  const base = context?.qualifiedName?.split("::").slice(0, -1) ?? [];
  let shared = 0;
  while (shared < base.length && shared < segments.length - 1 && base[shared] === segments[shared]) shared += 1;
  return segments.slice(shared).join("::");
}

function targetText(target: FilterTarget): string {
  switch (target.status) {
    case "resolved":
      return target.spelling;
    case "ambiguous":
      return `${labelName(target.candidates[0] ?? { name: "?", shortName: null, qualifiedName: null, source: null })}?`;
    case "unresolved":
      return "(unresolved)";
    case "unsupported":
      return "(unsupported)";
  }
}

function operandText(operand: FilterOperand): string {
  switch (operand.kind) {
    case "boolean":
      return String(operand.value);
    case "integer":
    case "real":
      return String(operand.value);
    case "string":
      return JSON.stringify(operand.value);
    case "element":
      return operand.spelling;
    case "metadata-feature":
      return `(as ${operand.metadataSpelling}).${operand.featureSpelling}`;
    case "unsettled":
      return targetText(operand.target);
  }
}

const OPERATORS = { eq: "==", ne: "!=", lt: "<", le: "<=", gt: ">", ge: ">=" } as const;

/** The conditions `not` takes without parentheses: its operand is a primary (KerML 8.2.5.8.1). */
const PRIMARY: ReadonlySet<FilterPredicate["kind"]> = new Set(["boolean", "truthy"]);

/** A filter condition as SysML text, parenthesised only where the grammar needs it. */
export function predicateText(predicate: FilterPredicate): string {
  // A condition the model could not read already words itself in parentheses.
  const primary = (inner: FilterPredicate) =>
    PRIMARY.has(inner.kind) || inner.kind === "unsupported" ? predicateText(inner) : `(${predicateText(inner)})`;
  const conjunct = (inner: FilterPredicate) => (inner.kind === "or" ? `(${predicateText(inner)})` : predicateText(inner));
  switch (predicate.kind) {
    case "boolean":
      return String(predicate.value);
    case "metadata":
      return `@${targetText(predicate.target)}`;
    case "compare":
      return `${operandText(predicate.left)} ${OPERATORS[predicate.operator]} ${operandText(predicate.right)}`;
    case "truthy":
      return operandText(predicate.operand);
    case "not":
      return `not ${primary(predicate.operand)}`;
    case "and":
      return `${conjunct(predicate.left)} and ${conjunct(predicate.right)}`;
    case "or":
      return `${predicateText(predicate.left)} or ${predicateText(predicate.right)}`;
    case "unsupported":
      return "(condition not evaluated)";
  }
}

function exposureText(exposure: ExposureSpec, view: ElementLabel): string {
  const target =
    exposure.target.status === "resolved"
      ? exposure.target.path
      : exposure.target.status === "ambiguous"
        ? `${relativeName(exposure.target.candidates[0], view)} (ambiguous)`
        : `(${exposure.target.status})`;
  const suffix = exposure.recursive ? "::**" : exposure.wildcard ? "::*" : "";
  const brackets = exposure.filters.map((filter) => `[${predicateText(filter.predicate)}]`).join("");
  return `expose ${target}${suffix}${brackets};`;
}

function filterLine(filter: FilterSpec, view: ElementLabel): TextLine {
  const line: TextLine = [run(`filter ${predicateText(filter.predicate)};`, "frameCode")];
  if (filter.origin === "inherited") line.push(run(`  from ${relativeName(filter.owner, view)}`, "frameMuted"));
  return line;
}

function obstacleText(obstacle: ExposureObstacle): string {
  switch (obstacle.kind) {
    case "exposure-unresolved":
      return "An expose names nothing this model declares.";
    case "exposure-ambiguous":
      return "An expose names more than one element.";
    case "exposure-unsupported":
      return "An expose has a form the model does not evaluate.";
    case "filter-unresolved":
      return `A filter could not be decided for ${labelName(obstacle.candidate)}: a name in it is unresolved.`;
    case "filter-ambiguous":
      return `A filter could not be decided for ${labelName(obstacle.candidate)}: a name in it is ambiguous.`;
    case "filter-unsupported":
      return `A filter could not be decided for ${labelName(obstacle.candidate)}: its form is not evaluated.`;
  }
}

/** The most `expose` lines a tree diagram's frame spells out. */
const MAX_NAMED_EXPOSES = 6;

const INCOMPLETE_TEXT: Record<string, string> = {
  "parse-recovery": "A document the view draws from has syntax errors.",
  "unsupported-syntax": "A document the view draws from uses syntax SysMVP does not support.",
  "non-converged": "Name resolution did not converge.",
  "relationship-unresolved": "A relationship the view draws is unresolved.",
  "relationship-ambiguous": "A relationship the view draws is ambiguous.",
  "relationship-unsupported": "A relationship the view draws is not supported.",
  "view-rendering-unresolved": "The view's rendering is unresolved.",
  "view-rendering-ambiguous": "The view's rendering is ambiguous.",
  "view-rendering-unsupported": "The view's rendering is not supported.",
  "geometry-facts-unavailable": "Geometry facts are not available.",
  "sequence-content-omitted": "The interaction has messages in a nested behavior, which the view does not draw.",
  "sequence-message-endpoint-outside-lifeline": "A message has an end on no lifeline of the interaction, so the view does not draw it.",
};

/** The frame of `input`. Notices are the module's words about content it could not draw. */
export function buildFrame(input: ViewInput, notices: readonly string[]): SceneFrame {
  const { product, specification } = input;
  const selected = product.selectedView;
  const definition = specification?.definitions[0]?.name ?? VIEW_DEFINITION_LABELS[selected.kind] ?? selected.kind;
  const title: TextLine = [run("«view» ", "frame"), run(specification ? labelName(specification.view) : selected.name, "frameStrong"), run(` : ${definition}`, "frame")];

  const lines: TextLine[] = [];
  const warnings: TextLine[] = [];
  if (specification) {
    const view = specification.view;
    // A tree of many elements, each exposed by name, would have a frame as tall as its drawing.
    const byName = (exposure: ExposureSpec) => !exposure.wildcard && !exposure.recursive && exposure.filters.length === 0 && exposure.target.status === "resolved";
    const named = specification.tree ? specification.exposures.filter(byName).length : 0;
    const counted = named > MAX_NAMED_EXPOSES;
    if (counted) lines.push([run(`${named} elements, each exposed by name`, "frameMuted")]);
    for (const exposure of specification.exposures) {
      if (counted && byName(exposure)) continue;
      const line: TextLine = [run(exposureText(exposure, view), "frameCode")];
      if (exposure.exposed !== null && (exposure.filters.length > 0 || specification.filters.length > 0)) {
        line.push(run(`  ${exposure.exposed} of ${exposure.candidates}`, "frameMuted"));
      }
      lines.push(line);
    }
    for (const filter of specification.filters) lines.push(filterLine(filter, view));
    if (specification.rendering.status === "resolved") {
      lines.push([run(`render ${specification.rendering.path};`, "frameCode")]);
    }
    const { selection } = specification;
    if (specification.filters.length > 0 || specification.exposures.some((exposure) => exposure.filters.length > 0)) {
      const parts = [`${selection.exposed} exposed`];
      if (selection.excluded > 0) parts.push(`${selection.excluded} excluded by filters`);
      if (selection.undecided > 0) parts.push(`${selection.undecided} undecided`);
      lines.push([run(parts.join(" · "), "frameMuted")]);
    }
    for (const obstacle of specification.obstacles) warnings.push([run(obstacleText(obstacle), "frameMuted")]);
  } else if (input.specificationError) {
    warnings.push([run(`The view's specification is unavailable: ${input.specificationError}.`, "frameMuted")]);
  } else {
    lines.push([run("Default view: the document's top-level members.", "frameMuted")]);
  }
  if (product.completeness.status === "incomplete") {
    const seen = new Set<string>();
    for (const reason of product.completeness.reasons) {
      const text = INCOMPLETE_TEXT[reason.code];
      // Exposure and filter reasons are worded from the specification's obstacles above.
      if (!text || seen.has(text)) continue;
      seen.add(text);
      warnings.push([run(text, "frameMuted")]);
    }
    if (warnings.length === 0 && notices.length === 0) warnings.push([run("The drawing may be incomplete.", "frameMuted")]);
  }
  for (const notice of notices) warnings.push([run(notice, "frameMuted")]);
  return { title, specification: lines, warnings };
}
