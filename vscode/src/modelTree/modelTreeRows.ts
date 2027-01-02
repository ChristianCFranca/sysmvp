// How a row of the model tree reads: its icon, its text and its place. No VS Code API here.
import type { ModelTreeRow } from "../generated/model-tree/ModelTreeRow";
import type { Form, Glyph } from "./modelTreeIcons";

/** The icon of a metaclass, by its name without `Definition` or `Usage`. */
const GLYPH_OF_KIND: Readonly<Record<string, Glyph>> = {
  Namespace: "package",
  Package: "package",
  LibraryPackage: "library",
  Part: "part",
  Item: "item",
  Occurrence: "occurrence",
  Reference: "reference",
  Attribute: "attribute",
  Enumeration: "enumeration",
  Metadata: "metadata",
  MetadataFeature: "metadata",
  Port: "port",
  Connection: "connection",
  Connector: "connection",
  Interface: "interface",
  Allocation: "allocation",
  FlowConnection: "flow",
  SuccessionFlow: "flow",
  BindingConnector: "bind",
  BindingConnectorAs: "bind",
  Dependency: "dependency",
  Action: "action",
  PerformAction: "action",
  AcceptAction: "accept",
  SendAction: "send",
  AssignmentAction: "assignment",
  TerminateAction: "terminate",
  IfAction: "if",
  WhileLoopAction: "loop",
  ForLoopAction: "loop",
  DecisionNode: "decision",
  MergeNode: "decision",
  ForkNode: "fork",
  JoinNode: "join",
  SuccessionAs: "transition",
  State: "state",
  ExhibitState: "state",
  Transition: "transition",
  Calculation: "calculation",
  Requirement: "requirement",
  Concern: "concern",
  Constraint: "constraint",
  AssertConstraint: "constraint",
  SatisfyRequirement: "satisfy",
  Case: "case",
  UseCase: "useCase",
  AnalysisCase: "analysis",
  VerificationCase: "verification",
  View: "view",
  Viewpoint: "viewpoint",
  Rendering: "rendering",
  Import: "import",
  Expose: "import",
  Alias: "alias",
  Comment: "comment",
  Documentation: "comment",
  TextualRepresentation: "comment",
};

/** Roles with an icon of their own, whatever the kind of the element that plays them. */
const GLYPH_OF_ROLE: Readonly<Record<string, Glyph>> = {
  subject: "subject",
  actor: "actor",
  stakeholder: "stakeholder",
  objective: "objective",
};

/** Roles a row names, because neither the name nor the kind says them. */
const NAMED_ROLES = new Set(["subject", "actor", "stakeholder", "objective", "entry", "do", "exit"]);

/** What supports an element and is none itself: it traces to nothing and no view draws it. */
const SUPPORT = new Set(["Import", "Expose", "Comment", "Documentation", "TextualRepresentation", "SuccessionAsUsage", "Alias"]);
export const isSupport = ({ kind }: Pick<ModelTreeRow, "kind">) => SUPPORT.has(kind);

/** KerML classifiers, which define as a SysML definition does. */
const CLASSIFIERS = new Set([
  "Type", "Classifier", "Class", "Structure", "Association", "AssociationStructure", "DataType", "Metaclass", "Behavior",
  "Function", "Predicate", "Interaction",
]);

export function iconOf({ kind, role, isReference, isMessage }: Pick<ModelTreeRow, "kind" | "role" | "isReference" | "isMessage">): { glyph: Glyph; form: Form } {
  const stem = kind.replace(/(Definition|Usage)$/, "");
  const isDefinition = kind.endsWith("Definition") || CLASSIFIERS.has(kind);
  const form: Form = isDefinition ? "definition" : isReference ? "reference" : "usage";
  if (kind === "EnumerationUsage" && role === "variant") return { glyph: "enumerationValue", form };
  if (isMessage) return { glyph: "message", form };
  return { glyph: (role && GLYPH_OF_ROLE[role]) || GLYPH_OF_KIND[stem] || "kerml", form };
}

export function labelOf({ shortName, label }: Pick<ModelTreeRow, "shortName" | "label">): string {
  return shortName && shortName !== label ? `${shortName}  ${label}` : label;
}

/** The grey text beside a label. */
export function descriptionOf({ label, detail, types, role }: Pick<ModelTreeRow, "label" | "detail" | "types" | "role">): string {
  const typed = `: ${types.join(", ")}`;
  // `action : Boil;` has no name, and its label says the type already.
  const says = types.length > 0 && !label.endsWith(typed) ? typed : undefined;
  return [detail ?? says, role && NAMED_ROLES.has(role) ? role : undefined].filter(Boolean).join("  ");
}

/** The metaclass in words: `part definition`, `satisfy requirement usage`. */
export function kindInWords(kind: string): string {
  return kind.replace(/([a-z])([A-Z])/g, "$1 $2").toLowerCase();
}

/** The characters of a text a tooltip has room for. */
const MAX_TEXT = 1500;

/** A text whose lines its author broke to fit the file, with one line for each paragraph and each
 * item of a list. */
export function unwrapped(text: string): string {
  const isItem = (line: string) => /^\s*([-*+•]|\d+[.)])\s/.test(line);
  const lines: string[] = [];
  for (const line of text.split("\n")) {
    const above = lines.at(-1);
    if (above && line.trim() && !isItem(line)) lines[lines.length - 1] = `${above} ${line.trim()}`;
    else lines.push(line.trimEnd());
  }
  const whole = lines.join("\n");
  return whole.length > MAX_TEXT ? `${whole.slice(0, MAX_TEXT).trimEnd()}…` : whole;
}

/** Packages first, then the rest, each by what the reader sees. */
export function alphabetically(rows: readonly ModelTreeRow[]): ModelTreeRow[] {
  const isPackage = ({ kind }: ModelTreeRow) => kind === "Package" || kind === "LibraryPackage";
  return [...rows].sort(
    (left, right) =>
      Number(isPackage(right)) - Number(isPackage(left)) ||
      labelOf(left).localeCompare(labelOf(right), undefined, { numeric: true, sensitivity: "base" }),
  );
}
