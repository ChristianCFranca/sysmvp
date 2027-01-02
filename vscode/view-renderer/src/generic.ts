// The generic content builder: a faithful, notation-neutral drawing of any diagram product.
// View-kind modules start from it and specialise what their view needs; a kind without a module
// is drawn with it as is.
//
// It reads only typed product facts: exposed roots, node ownership, compartments, metaclass,
// notation role, typing labels and edges. It decides presentation (what is a box, what is a
// compartment line, where an edge attaches when its end is not drawn), never model meaning.
import type { DiagramProduct, ProductEdge, ProductNode, Projection } from "./input.ts";
import type { BuildContext } from "./registry.ts";
import { run, walkNodes, type SceneCompartment, type SceneContent, type SceneEdge, type SceneNode, type ScenePort, type TextLine } from "./scene.ts";

/**
 * The kind a product edge is drawn as. The product publishes a `succession flow` as a `flow`
 * edge whose usage is a `SuccessionFlowUsage`; it is drawn as `successionFlow` (8.2.3.16
 * `succession-flow`: a dashed line).
 */
export function drawnEdgeKind(edge: ProductEdge, nodes: readonly ProductNode[]): string {
  return edge.kind === "flow" && nodes[edge.origin]?.metaclass === "SuccessionFlowUsage" ? "successionFlow" : edge.kind;
}

/** Edge kinds that state ownership; the generic builder nests or lists instead of drawing them. */
export const MEMBERSHIP_EDGE_KINDS: ReadonlySet<string> = new Set(["containment", "noncomposite-membership"]);

export interface GenericOptions {
  /**
   * How many levels below the exposed roots are drawn as nested boxes. Deeper members are listed
   * in their owner's compartments. `Infinity` nests everything.
   */
  depth: number;
  /** Metaclasses drawn as ports on their owner's border instead of as boxes. */
  portMetaclasses?: ReadonlySet<string>;
  /** Draw annotating elements (documentation, comments) as boxes rather than skipping them. */
  annotations?: boolean;
  /** Members drawn neither as boxes nor as compartment lines (an exposed root is always drawn). */
  omit?: (node: ProductNode, index: number) => boolean;
}

const DEFAULT_PORTS: ReadonlySet<string> = new Set(["PortUsage"]);

const KEYWORDS: Record<string, string> = {
  ReferenceUsage: "ref",
  AttributeUsage: "attribute",
  AttributeDefinition: "attribute def",
  CalculationUsage: "calc",
  CalculationDefinition: "calc def",
  EnumerationUsage: "enum",
  EnumerationDefinition: "enum def",
  PerformActionUsage: "perform",
  AcceptActionUsage: "accept",
  SendActionUsage: "send",
  AssignmentActionUsage: "assign",
  ExhibitStateUsage: "exhibit",
  SatisfyRequirementUsage: "satisfy",
  IncludeUseCaseUsage: "include",
  AssertConstraintUsage: "assert constraint",
  BindingConnectorAsUsage: "binding",
  SuccessionAsUsage: "succession",
  AnalysisCaseUsage: "analysis",
  AnalysisCaseDefinition: "analysis def",
  VerificationCaseUsage: "verification",
  VerificationCaseDefinition: "verification def",
  Documentation: "doc",
  Comment: "comment",
  MetadataUsage: "metadata",
  MetadataDefinition: "metadata def",
  LibraryPackage: "library package",
};

/** The SysML keyword a node's metaclass is declared with (`PartDefinition` -> `part def`). */
export function keywordOf(metaclass: string): string {
  const known = KEYWORDS[metaclass];
  if (known) return known;
  const words = metaclass
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .toLowerCase()
    .split(" ");
  const last = words[words.length - 1];
  if (last === "usage") return words.slice(0, -1).join(" ");
  if (last === "definition") return [...words.slice(0, -1), "def"].join(" ");
  return words.join(" ");
}

const childrenCache = new WeakMap<Projection, Map<number, number[]>>();

export function childrenOf(projection: Projection, index: number): number[] {
  let children = childrenCache.get(projection);
  if (!children) {
    children = new Map();
    projection.nodes.forEach((node, child) => {
      if (node.owner === null) return;
      const list = children!.get(node.owner) ?? [];
      list.push(child);
      children!.set(node.owner, list);
    });
    childrenCache.set(projection, children);
  }
  return children.get(index) ?? [];
}

/** The prefix metadata keywords (`#sysReq`) an element was declared with, in authored order. */
export function prefixKeywords(projection: Projection, index: number): string[] {
  return childrenOf(projection, index)
    .map((child) => projection.nodes[child].prefixKeyword)
    .filter((keyword): keyword is string => typeof keyword === "string");
}

/**
 * The prefix of a declaration as written, before its kind keyword: the language-defined keywords
 * (`ref`, `abstract`, ...), then the user-defined ones (`#mop`). This is the grammar's order:
 * `UsagePrefix = UnextendedUsagePrefix UsageExtensionKeyword*` (and likewise `DefinitionPrefix`).
 */
export function declarationPrefix(node: ProductNode, keywords: readonly string[]): string[] {
  return [...(node.declarationPrefix ?? []), ...keywords.map((keyword) => `#${keyword}`)];
}

/** `«ref #mop part»`: the name compartment's keyword line (8.2.3.6, `'«' UsagePrefix 'part' '»'`). */
export function keywordLine(node: ProductNode, keywords: readonly string[], kind = keywordOf(node.metaclass)): TextLine {
  return [run(`«${[...declarationPrefix(node, keywords), kind].join(" ")}»`, "keyword")];
}

/** The labels of a node's resolved types; unsettled typing is said in words, never guessed. */
export function typeLabels(node: ProductNode): string[] {
  switch (node.typing.status) {
    case "resolved":
    case "partial":
      return node.typing.types.map((type) => type.label);
    case "absent":
      return [];
    case "ambiguous":
      return ["(ambiguous type)"];
    default:
      return [`(${node.typing.status} type)`];
  }
}

/** The last segment of a qualified name, the way a type is labelled in the product. */
function simpleName(qualifiedName: string): string {
  const segments = qualifiedName.split("::");
  return segments[segments.length - 1] ?? qualifiedName;
}

/** The labels of the flow's payload types, from its `flowPayloadType` relationships. */
export function payloadLabels(product: DiagramProduct, flow: number): string[] {
  return relatedLabels(product, flow, "flowPayloadType", "payload");
}

/**
 * What a flow's declaration says, `name : FlowType of Payload` and each shorter form: `: FlowType`,
 * `name of Payload`, or `Payload` alone (8.2.3.16 `flow-label`). Empty when it says nothing.
 */
export function flowDeclaration(context: BuildContext, flow: number): TextLine {
  const node = context.projection.nodes[flow];
  const line: TextLine = [];
  const types = node ? typeLabels(node) : [];
  const name = identification(node);
  if (name) line.push(run(name, "edgeLabel"));
  if (types.length > 0) line.push(run(`${name ? " : " : ": "}${types.join(", ")}`, "edgeLabel"));
  const payload = payloadLabels(context.product, flow);
  if (payload.length > 0) {
    if (line.length > 0) line.push(run(" of ", "edgeKeyword"));
    line.push(run(payload.join(", "), "edgeLabel"));
  }
  return line;
}

/** The flow's declaration, or its keyword when that says nothing. */
export function flowLabel(context: BuildContext, flow: number): TextLine {
  const line = flowDeclaration(context, flow);
  if (line.length > 0) return line;
  return [run(`«${keywordOf(context.projection.nodes[flow]?.metaclass ?? "FlowUsage")}»`, "edgeKeyword")];
}

/** What an event that has no name of its own stands for: `event braking;` (8.3.9.2). */
export function referencedLabel(product: DiagramProduct, event: number): string {
  return relatedLabels(product, event, "referenceSubsetting", "event")[0] ?? "";
}

const SATISFY_METACLASS = "SatisfyRequirementUsage";

/** What an unnamed satisfy names: `satisfy leve;` says `leve` (Table 20, satisfy requirements compartment). */
function satisfiedLabel(product: DiagramProduct, satisfy: number): string | undefined {
  return relatedLabels(product, satisfy, "satisfySource", "requirement")[0];
}

function relatedLabels(product: DiagramProduct, source: number, kind: Projection["relationships"][number]["kind"], what: string): string[] {
  const labels: string[] = [];
  for (const relationship of product.projection.relationships) {
    if (relationship.source !== source || relationship.kind !== kind) continue;
    const target = relationship.target;
    if ("node" in target) {
      const node = product.projection.nodes[target.node];
      if (node?.name) labels.push(node.name);
    } else if ("reference" in target) {
      const reference = product.references[target.reference];
      if (reference?.kind === "qualified-name") labels.push(simpleName(reference.qualifiedName));
    } else {
      labels.push(`(${target.status} ${what})`);
    }
  }
  return labels;
}

/** `<shortName> name`: how a declaration identifies its element (8.2.2.2 `Identification`), wherever
 * the notation writes a declaration. Empty when it has neither name. */
export function identification(node: Pick<ProductNode, "name" | "shortName"> | undefined): string {
  return [node?.shortName && `<${node.shortName}>`, node?.name].filter(Boolean).join(" ");
}

/** The identification of a box, its short name set apart from its name. */
export function identificationLine(node: ProductNode): TextLine {
  const line: TextLine = [];
  if (node.shortName) line.push(run(`<${node.shortName}>`, "shortName"));
  if (node.shortName && node.name) line.push(run(" ", "name"));
  if (node.name) line.push(run(node.name, "name"));
  return line;
}

/** `<shortName> name` of a relationship, as the label of its line, or nothing when it has neither
 * (`rel-name = Identification`, 8.2.3.2). */
export function relationshipNameLine(node: ProductNode): TextLine {
  const line: TextLine = [];
  if (node.shortName) line.push(run(`<${node.shortName}>${node.name ? " " : ""}`, "edgeKeyword"));
  if (node.name) line.push(run(node.name, "edgeLabel"));
  return line;
}

/** `<shortName> name : Type [m]`, the name line of a box (8.2.3.6 `definition-name-with-alias`,
 * `usage-name-with-alias`). */
export function nameLine(node: ProductNode): TextLine {
  const types = typeLabels(node);
  const line = identificationLine(node);
  if (types.length > 0) line.push(run(line.length > 0 ? " : " : ": ", "type"), run(types.join(", "), "type"));
  if (node.multiplicity) line.push(run(` ${node.multiplicity}`, "type"));
  if (line.length === 0) line.push(run(`(${keywordOf(node.metaclass)})`, "keyword"));
  return line;
}

/** The textual symbol a type relationship is written with in a declaration (7.6.2, 7.6.3). */
const TYPE_RELATIONSHIP_SYMBOLS: Record<string, string> = {
  specializes: ":>",
  subsetting: ":>",
  referenceSubsetting: "::>",
  redefinition: ":>>",
};

/** An authored specialization, subsetting or redefinition of a declaration. */
export interface DeclaredRelationship {
  symbol: string;
  /** The name of the general element. */
  label: string;
  /** The general element's node, when the product has one. */
  target?: number;
}

const declaredCache = new WeakMap<Projection, Map<number, DeclaredRelationship[]>>();

/**
 * The type relationships an element was declared with, whether or not their general end is in the
 * view. An end that has the declaration's own name is told apart by its owner's
 * (`mass :> ISQBase::mass`).
 */
export function declaredRelationships(context: BuildContext, index: number): DeclaredRelationship[] {
  const { projection } = context;
  let declared = declaredCache.get(projection);
  if (!declared) {
    declared = new Map();
    for (const { source, kind, target } of projection.relationships) {
      const symbol = TYPE_RELATIONSHIP_SYMBOLS[kind];
      if (!symbol || target.status !== "resolved") continue;
      const node = "node" in target ? target.node : undefined;
      const reference = context.product.references[node === undefined ? (target as { reference: number }).reference : projection.nodes[node].reference];
      const path = reference?.kind === "qualified-name" ? qualifiedNameSegments(reference.qualifiedName) : [];
      const name = (node === undefined ? undefined : projection.nodes[node].name) ?? path.at(-1)?.replace(/^'(.*)'$/, "$1");
      if (!name) continue;
      const specific = projection.nodes[source];
      const label = name === specific.name && !specific.nameIsImplied && path.length > 1 ? path.slice(-2).join("::") : name;
      const list = declared.get(source) ?? [];
      list.push({ symbol, label, target: node });
      declared.set(source, list);
    }
    declaredCache.set(projection, declared);
  }
  return declared.get(index) ?? [];
}

/** The segments of a qualified name; a `::` inside a quoted name does not separate. */
function qualifiedNameSegments(qualifiedName: string): string[] {
  return qualifiedName.match(/'(?:\\.|[^'\\])*'|[^:']+/g) ?? [];
}

/** The longest value or expression a line writes in full, in characters. */
const VALUE_MAX_LENGTH = 48;

/** `= 600 [m]`, cut at a readable length: the declaration is one click away. */
export function valueText(valuePart: string): string {
  const characters = [...valuePart];
  return characters.length <= VALUE_MAX_LENGTH ? valuePart : `${characters.slice(0, VALUE_MAX_LENGTH - 1).join("").trimEnd()}…`;
}

/**
 * The text of an action node (`payload via sender to receiver`, `target := value`) in lines of a
 * readable length, broken between words. It is never cut: what comes last is the receiver, half of
 * the `send-action-expression` (8.2.3.17). A longer word has a line of its own.
 */
export function actionTextLines(text: string): string[] {
  const lines: string[] = [];
  for (const word of text.match(/\S+\s*/g) ?? []) {
    const last = lines.at(-1);
    if (last !== undefined && [...(last + word).trimEnd()].length <= VALUE_MAX_LENGTH) lines[lines.length - 1] = last + word;
    else lines.push(word);
  }
  return lines.map((line) => line.trimEnd());
}

/**
 * A member as a compartment line. A compartment element is `el-prefix? UsagePrefix usage-cp` with
 * `usage-cp = usageDeclaration ValuePart?` (8.2.3.4, 8.2.3.6): `^` marks an inherited member;
 * `UsagePrefix` is the direction and the other language-defined prefix keywords, then the
 * user-defined ones (`#mop`); then the declaration with its relationships, and its value:
 * `^in ref #mop <shortName> name : Type [m] :> general = value`. An unnamed redefinition is written without a
 * name, `:>> general : Type` (Table 5).
 */
export function memberLine(context: BuildContext, index: number, inherited: boolean): TextLine {
  const node = context.projection.nodes[index];
  const types = typeLabels(node);
  const relationships = declaredRelationships(context, index);
  const satisfies = node.metaclass === SATISFY_METACLASS;
  const line: TextLine = [];
  if (inherited) line.push(run("^", "memberType"));
  if (node.direction) line.push(run(`${node.direction} `, "memberType"));
  const prefix = declarationPrefix(node, prefixKeywords(context.projection, index));
  if (prefix.length > 0) line.push(run(`${prefix.join(" ")} `, "memberType"));
  // The name an unnamed redefinition takes is the one its `:>>` says, so that comes first. The name
  // of an unnamed `frame c;` or `include u;` is the one it references, and it is said once, as
  // written there.
  const naming = node.nameIsImplied ? relationships.find(({ symbol }) => symbol === ":>>") : undefined;
  const referenced = node.nameIsImplied && !naming ? relationships.find(({ symbol }) => symbol === "::>") : undefined;
  if (naming) line.push(run(`${naming.symbol} `, "memberType"), run(naming.label, "member"));
  else line.push(run(identification(node) || (satisfies ? satisfiedLabel(context.product, index) : undefined) || keywordOf(node.metaclass), "member"));
  // A conjugated port is typed `~P` (8.2.3.12).
  if (types.length > 0) line.push(run(" : ", "memberType"), run(`${node.conjugated ? "~" : ""}${types.join(", ")}`, "memberType"));
  if (node.multiplicity) line.push(run(` ${node.multiplicity}`, "memberType"));
  for (const relationship of relationships) {
    if (relationship !== naming && relationship !== referenced) line.push(run(` ${relationship.symbol} ${relationship.label}`, "memberType"));
  }
  if (node.valuePart) line.push(run(` ${valueText(node.valuePart)}`, "memberType"));
  // Without `by`, the element whose compartment this is satisfies the requirement (7.21.4).
  const by = satisfies ? relatedLabels(context.product, index, "satisfyTarget", "element") : [];
  if (by.length > 0) line.push(run(` by ${by.join(", ")}`, "memberType"));
  return line;
}

/** A doc comment as compartment lines: one line per paragraph, wrapped by the shape painter (`wrappingBox`). */
export function documentationLines(texts: readonly string[]): TextLine[] {
  return texts.flatMap((text) =>
    text
      .split(/\n\s*\n/)
      .map((paragraph) => paragraph.split(/\s*\n\s*/).join(" ").trim())
      .filter((paragraph) => paragraph.length > 0)
      .map((paragraph) => [run(paragraph, "docText")]),
  );
}

/**
 * A metadata usage as lines of a `metadata` compartment: the name of its definition, then one
 * indented `name = value` line for each feature it gives a value, as in Table 26. The values wrap
 * like documentation (`wrappingBox`): a rationale is a text, and it is read here.
 */
export function metadataLines(context: BuildContext, index: number, inherited: boolean): TextLine[] {
  const { projection } = context;
  const node = projection.nodes[index];
  const types = typeLabels(node);
  const name = node.name || types.length === 0
    ? memberLine(context, index, inherited)
    : [...(inherited ? [run("^", "memberType")] : []), run(types.join(", "), "member")];
  const values = (owner: number, indent: string): TextLine[] =>
    childrenOf(projection, owner).flatMap((child) => {
      const feature = projection.nodes[child];
      if (feature.notationRole === "annotation") return [];
      const nested = values(child, `${indent}  `);
      if (!feature.valuePart && nested.length === 0) return [];
      return [[run(`${indent}${feature.name ?? keywordOf(feature.metaclass)}${feature.valuePart ? ` ${feature.valuePart}` : ""}`, "docText")], ...nested];
    });
  return [name, ...values(index, "  ")];
}

/** A member of a compartment and whether its owner inherits it. */
export interface CompartmentMember {
  index: number;
  inherited: boolean;
}

/**
 * The compartments of a node, one of each kind: a compartment lists the inherited members (`^`)
 * and then the node's own (Tables 4 and 5), each in the order of the model text. The conjugated
 * port definition (`~P`) that every port definition declares implicitly (7.12.3) is left out: it
 * says nothing the port definition does not. The requirements an element declares and the ones it
 * satisfies are in the same product compartment, and in two here (Table 20).
 */
export function compartmentsOf(projection: Projection, node: ProductNode): { kind: string; members: CompartmentMember[] }[] {
  const byKind = new Map<string, CompartmentMember[]>();
  for (const { kind, provenance, members } of node.compartments) {
    const inherited = provenance === "inherited";
    const listed = members
      .filter((index) => projection.nodes[index].metaclass !== "ConjugatedPortDefinition")
      .map((index) => ({ index, inherited }));
    const known = byKind.get(kind) ?? [];
    byKind.set(kind, inherited ? [...listed, ...known] : [...known, ...listed]);
  }
  return [...byKind].flatMap(([kind, members]) => {
    if (kind !== "requirements") return [{ kind, members }];
    const satisfies = ({ index }: CompartmentMember) => projection.nodes[index].metaclass === SATISFY_METACLASS;
    return [
      { kind, members: members.filter((member) => !satisfies(member)) },
      { kind: "satisfy requirements", members: members.filter(satisfies) },
    ].filter((compartment) => compartment.members.length > 0);
  });
}

/** The compartments that say who takes part in a case, before its objective. */
const PARTICIPANTS: ReadonlySet<string> = new Set(["subject", "actors", "stakeholders"]);

/**
 * `compartments` with the objective of the case `node` in an `objective` compartment (8.2.3.22),
 * after its subject and its actors. The text of an objective is a documentation and wraps like one.
 */
export function withObjective(node: ProductNode, compartments: readonly SceneCompartment[]): SceneCompartment[] {
  if (!node.objective) return [...compartments];
  const inherited = node.objectiveIsInherited ? [run("^", "memberType")] : [];
  const lines = node.objectiveIsName ? [[...inherited, run(node.objective, "member")]] : documentationLines([node.objective]).map((line, index) => (index === 0 && node.objectiveIsInherited ? [run(`^ ${line[0].text}`, "docText")] : line));
  const objective: SceneCompartment = { title: "objective", lines };
  const leading = compartments.filter(({ title }) => PARTICIPANTS.has(title ?? ""));
  return [...leading, objective, ...compartments.filter((compartment) => !leading.includes(compartment))];
}

/**
 * The view inside a box that other compartments come before is a compartment too, with a title
 * (`action-flow-compartment`, 8.2.3.17; `state-transition-compartment`, 8.2.3.18), or its steps
 * would read as members of the compartment above them. Right under the name it needs none: the box
 * is then `name-compartment`, `action-flow-view` (8.2.3.17, Annex A Figure 67).
 */
export function withGraphicalCompartment(draft: SceneNode, title: string): SceneNode {
  if (draft.children.length === 0 || draft.compartments.length === 0) return draft;
  return { ...draft, compartments: [...draft.compartments, { title, lines: [] }] };
}

/** The shape painter a notation role is drawn with by default. */
export function shapeForRole(node: ProductNode): string {
  switch (node.notationRole) {
    case "definition":
      return "definition";
    case "usage":
      return "usage";
    case "reference-usage":
      return "reference";
    case "namespace":
      return "package";
    case "annotation":
      return "note";
    case "unsupported":
      return "unsupported";
  }
}

export const nodeId = (index: number) => `n${index}`;
export const edgeId = (index: number) => `e${index}`;

/**
 * A prefix metadata annotation (`#mop` in `#mop attribute x`). Its keyword is drawn in its owner's
 * keyword line or compartment line, so it is not listed as a member of its own.
 */
export function isPrefixAnnotation(node: ProductNode): boolean {
  return typeof node.prefixKeyword === "string";
}

/**
 * The draft node for one product node, before any notation decorates it. The name compartment's
 * keyword line carries the user-defined keywords the element was declared with (8.2.3.6, 8.2.3.7:
 * `'«' UsagePrefix 'attribute' '»'`, e.g. `«#mop attribute»`; Figure 74 shows `«#Safety»`).
 */
export function draftNode(node: ProductNode, index: number, keywords: readonly string[] = []): SceneNode {
  return {
    id: nodeId(index),
    shape: shapeForRole(node),
    header: [keywordLine(node, keywords), nameLine(node)],
    compartments: [],
    children: [],
    ports: [],
    ref: { node: index },
  };
}

function portDirection(node: ProductNode): ScenePort["direction"] {
  const direction = node.direction ?? node.featureDirection;
  return direction === "in" || direction === "out" || direction === "inout" ? direction : undefined;
}

export function draftPort(node: ProductNode, index: number): ScenePort {
  const types = typeLabels(node);
  const label: TextLine = [run(identification(node), "port")];
  if (types.length > 0) label.push(run(" : ", "portType"), run(`${node.conjugated ? "~" : ""}${types.join(", ")}`, "portType"));
  return {
    id: nodeId(index),
    shape: "port",
    direction: portDirection(node),
    conjugated: node.conjugated,
    label,
    ref: { node: index },
  };
}

/** The product edges that are drawn as edges rather than as nodes: their origin is a node of its own. */
export function edgeElementNodes(edges: readonly ProductEdge[]): Set<number> {
  const origins = new Set<number>();
  for (const edge of edges) {
    if (MEMBERSHIP_EDGE_KINDS.has(edge.kind)) continue;
    if (edge.origin !== edge.source && edge.origin !== edge.target) origins.add(edge.origin);
  }
  return origins;
}

/** Builds the generic content of the product in `context`. */
export function genericContent(context: BuildContext, options: GenericOptions): SceneContent {
  const { projection, registry } = context;
  const nodes = projection.nodes;
  const ports = options.portMetaclasses ?? DEFAULT_PORTS;
  const edgeElements = edgeElementNodes(projection.edges);
  const children = new Map<number, number[]>();
  nodes.forEach((node, index) => {
    if (node.owner === null) return;
    const list = children.get(node.owner) ?? [];
    list.push(index);
    children.set(node.owner, list);
  });

  /** Scene id each drawn product node got: a box or a port. */
  const drawn = new Map<number, string>();
  const isAnnotation = (node: ProductNode) => node.notationRole === "annotation" && !options.annotations;

  const decorate = (draft: SceneNode, index: number): SceneNode => {
    const notation = registry.element(nodes[index], context);
    return notation ? notation.decorate(draft, nodes[index], index, context) : draft;
  };

  const placement = (index: number) => registry.element(nodes[index], context)?.placement?.(nodes[index], index, context);

  /** The box of a product node. Members placed `beside` it are added to `siblings`, after it. */
  const box = (index: number, level: number, siblings: SceneNode[]): SceneNode => {
    const node = nodes[index];
    const draft = draftNode(node, index, prefixKeywords(projection, index));
    drawn.set(index, draft.id);
    const nested = new Set<number>();
    const beside: SceneNode[] = [];
    for (const child of children.get(index) ?? []) {
      const childNode = nodes[child];
      if (edgeElements.has(child) || isAnnotation(childNode) || options.omit?.(childNode, child)) continue;
      if (placement(child) === "beside") {
        // A member that is also an exposed root is drawn once.
        if (!drawn.has(child)) box(child, level, beside);
        nested.add(child);
      } else if (ports.has(childNode.metaclass)) {
        draft.ports.push(draftPort(childNode, child));
        drawn.set(child, nodeId(child));
        nested.add(child);
      } else if (level < options.depth) {
        box(child, level + 1, draft.children);
        nested.add(child);
      }
    }
    draft.compartments = compartmentsOf(projection, node)
      .map(({ kind, members }): SceneCompartment => ({
        title: kind,
        lines: members
          // Relationship elements (connections, successions, transitions) are drawn as edges,
          // not listed as features.
          .filter(({ index: member }) => !nested.has(member) && !edgeElements.has(member) && !isPrefixAnnotation(nodes[member]) && !options.omit?.(nodes[member], member))
          .map((member) => memberLine(context, member.index, member.inherited)),
      }))
      .filter((compartment) => compartment.lines.length > 0);
    // A package whose members are drawn inside it carries its name in the tab (8.2.3.5).
    if (node.notationRole === "namespace" && draft.children.length > 0) {
      draft.shape = "package-with-name-in-tab";
      draft.header = [node.metaclass === "Package" ? identificationLine(node) : [...draft.header[0], run(" ", "keyword"), ...draft.header[1]]];
    }
    const decorated = decorate(draft, index);
    siblings.push(decorated, ...beside);
    return decorated;
  };

  const roots = projection.exposedRoots.filter((root) => !isAnnotation(nodes[root]) || options.annotations);
  const sceneNodes: SceneNode[] = [];
  for (const root of roots) if (!drawn.has(root)) box(root, 0, sceneNodes);

  // An edge whose end is not drawn attaches to the nearest drawn owner of that end. When both
  // ends meet in one box the edge says nothing the box does not, so it is left out.
  const attach = (index: number): string | undefined => {
    let current: number | null = index;
    while (current !== null) {
      const id = drawn.get(current);
      if (id) return id;
      current = nodes[current]?.owner ?? null;
    }
    return undefined;
  };

  const sceneEdges: SceneEdge[] = [];
  projection.edges.forEach((edge, index) => {
    if (MEMBERSHIP_EDGE_KINDS.has(edge.kind)) return;
    const source = attach(edge.source);
    const target = attach(edge.target);
    if (!source || !target || source === target) return;
    const draft: SceneEdge = {
      id: edgeId(index),
      source,
      target,
      style: "relationship",
      labels: [],
      ref: { edge: index, node: edge.origin },
    };
    const notation = registry.edge(edge, context);
    const decorated = notation ? notation.decorate(draft, edge, index, context) : draft;
    if (decorated) sceneEdges.push(decorated);
  });

  return withoutBoxesDrawnAsEdges({ nodes: sceneNodes, edges: sceneEdges, layoutOptions: {}, notices: [] }, edgeElements);
}

/**
 * An exposed relationship element (a connection, a derivation) that is drawn as an edge is not
 * also drawn as a box, as for nested ones. Without a drawn edge it keeps its box.
 * `edgeElements` is `edgeElementNodes` of the product's edges.
 */
export function withoutBoxesDrawnAsEdges(content: SceneContent, edgeElements: ReadonlySet<number>): SceneContent {
  const drawnAsEdge = new Set(content.edges.map((edge) => edge.ref?.node).filter((origin) => origin !== undefined && edgeElements.has(origin)));
  const kept = content.nodes.filter((node) => node.ref?.node === undefined || !drawnAsEdge.has(node.ref.node));
  if (kept.length === content.nodes.length) return content;
  const removed = new Set(
    [...walkNodes(content.nodes.filter((node) => !kept.includes(node)))].flatMap((node) => [node.id, ...node.ports.map((port) => port.id)]),
  );
  return { ...content, nodes: kept, edges: content.edges.filter((edge) => !removed.has(edge.source) && !removed.has(edge.target)) };
}
