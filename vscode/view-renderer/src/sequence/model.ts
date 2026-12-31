// Sequence View (SysML v2 9.2.20.2.7): "time ordering of event occurrences on lifelines of exposed
// features", with the messages between them.
//
// This module turns the product's sequence scene into names to draw and decides nothing semantic:
// which events exist, the lifeline each one is on, their order, their place from top to bottom and
// where the model contradicts itself all come from the product.
import type { DiagramProduct } from "../../../src/generated/diagram-product/DiagramProduct.ts";
import type { SequenceClosing } from "../../../src/generated/diagram-product/SequenceClosing.ts";
import type { SequenceEndpoint } from "../../../src/generated/diagram-product/SequenceEndpoint.ts";
import type { SequenceHead } from "../../../src/generated/diagram-product/SequenceHead.ts";
import type { SequenceRow } from "../../../src/generated/diagram-product/SequenceRow.ts";
import { buildFrame } from "../frame.ts";
import { identification, payloadLabels, referencedLabel, typeLabels } from "../generic.ts";
import type { Projection, ViewInput } from "../input.ts";
import type { SceneFrame } from "../scene.ts";

/** Indexes named `node` are into the product's nodes; every other index is into a list of the model. */
export interface SequenceModel {
  frame: SceneFrame;
  lifelines: Lifeline[];
  events: SequenceEventMark[];
  /** The messages whose two ends the model resolves. The frame says when there are others. */
  messages: SequenceMessageLine[];
  successions: SequenceSuccessionLine[];
  phases: SequencePhaseBand[];
  rows: SequenceRow[];
  contradictions: SequenceConflict[];
}

export interface Lifeline {
  node: number;
  /** Names it across edits of the model, for what the reader chose to see. */
  key: string;
  keyword: SequenceHead;
  name: string;
  /** `: Type [2]`, or nothing. */
  type: string;
  /** On the lifeline of a port, that of the part that has it. */
  owner: number | null;
}

export interface SequenceEventMark {
  node: number | null;
  /** Names it across edits of the model, for the one the reader follows. */
  key: string;
  lifeline: number;
  /** The name and the multiplicity: `readingSent [0..*]`. Empty when the model declares no event. */
  name: string;
  hasMultiplicity: boolean;
  /** Declared by a `perform`, which is a kind of event (7.17.6). */
  performed: boolean;
  /** The events it comes right after. `orderOf` tells the order of any two. */
  follows: readonly number[];
}

export interface SequenceMessageLine {
  node: number;
  key: string;
  name: string;
  /** `of Clearance`, or nothing. */
  item: string;
  /** The source event and the target event. */
  ends: readonly [number, number];
}

export interface SequenceSuccessionLine {
  ends: readonly [number, number];
  /** The source range that declares it, when it has one of its own. */
  source: number | null;
}

export interface SequencePhaseBand {
  node: number;
  key: string;
  name: string;
  owner: number | null;
  /** The phases it comes right after. */
  follows: readonly number[];
  /** On a phase the reader closed: what it holds, and which of its lifelines are drawn. */
  closed: { messages: number; lifelines: number; visible: number[] } | null;
}

/** Statements that cannot all hold. */
export interface SequenceConflict {
  /** The statement that closes the cycle, unless what the reader chose to see leaves it out. */
  closing: SequenceClosing | null;
  events: number[];
}

type SequenceProjection = Extract<Projection, { kind: "sequence-view" }>;

function resolvedEvent(end: SequenceEndpoint): number | undefined {
  return end.status === "resolved" ? end.event : undefined;
}

/** `The order contradicts itself: released → ordered → released.` Each one happens before the next:
 * an event, a phase, a message between two parts, or an occurrence that has no place in the view. */
function conflictNotices({ completeness }: DiagramProduct, name: (node: number) => string): string[] {
  return completeness.reasons.flatMap((reason) => {
    if (reason.code !== "sequence-ordering-cycle") return [];
    const steps = reason.elements.map(name);
    return [`The order contradicts itself: ${[...steps, steps[0]].join(" → ")}.`];
  });
}

export function buildSequence(input: ViewInput): SequenceModel {
  const projection = input.product.projection;
  if (projection.kind !== "sequence-view") throw new Error(`${projection.kind} is not a sequence-view.`);
  const { scene, nodes }: SequenceProjection = projection;
  const withMultiplicity = (name: string, node: number | null) => [name, node === null ? null : nodes[node].multiplicity].filter(Boolean).join(" ");

  const lifelines = scene.lifelines.map(({ node, head, owner }): Lifeline => {
    const types = typeLabels(nodes[node]);
    const type = types.length > 0 ? `: ${nodes[node].conjugated ? "~" : ""}${types.join(", ")}` : "";
    return { node, key: nodes[node].presentationKey, keyword: head, name: identification(nodes[node]), type: withMultiplicity(type, node), owner };
  });
  // An event that the model does not declare is named by the message it is an end of.
  const endOf = (event: number) => scene.messages.flatMap(({ node, source, target }) => [source, target].flatMap((end, position) =>
    resolvedEvent(end) === event ? [`${nodes[node].presentationKey}#${position === 0 ? "source" : "target"}`] : []))[0];
  const nameOf = (node: number) => withMultiplicity(nodes[node].name ?? referencedLabel(input.product, node), node);
  const events = scene.events.map(({ node, lifeline, follows }, event): SequenceEventMark => ({
    node,
    key: node === null ? (endOf(event) ?? "") : nodes[node].presentationKey,
    lifeline,
    name: node === null ? "" : nameOf(node),
    hasMultiplicity: node !== null && nodes[node].multiplicity !== null,
    performed: node !== null && nodes[node].metaclass === "PerformActionUsage",
    follows,
  }));
  const messages = scene.messages.flatMap((message): SequenceMessageLine[] => {
    const source = resolvedEvent(message.source);
    const target = resolvedEvent(message.target);
    if (source === undefined || target === undefined) return [];
    const items = payloadLabels(input.product, message.node);
    return [{
      node: message.node,
      key: nodes[message.node].presentationKey,
      name: withMultiplicity(message.label ?? "", message.node),
      item: items.length > 0 ? `of ${items.join(", ")}` : "",
      ends: [source, target],
    }];
  });
  const contradictions = scene.contradictions.map(({ closing, events: cycle }): SequenceConflict => ({ closing, events: cycle }));
  return {
    frame: buildFrame(input, conflictNotices(input.product, nameOf)),
    lifelines,
    events,
    messages,
    successions: scene.successions.map(({ source, target, navigation }) => ({ ends: [source, target], source: navigation })),
    phases: scene.phases.map(({ node, owner, follows }) => ({ node, key: nodes[node].presentationKey, name: identification(nodes[node]), owner, follows, closed: null })),
    rows: scene.rows,
    contradictions,
  };
}
