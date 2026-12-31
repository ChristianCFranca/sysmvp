// What is left of a large Sequence View when the reader closes phases or isolates a lifeline. The
// result is a smaller model that is laid out like any other. The order between what stays is that
// of the product: events that others stood between keep what the model says about them.
import { orderOf, rightAfter, type EventOrder } from "./order.ts";
import type { SequenceConflict, SequenceModel, SequencePhaseBand } from "./model.ts";

/** Phases and lifelines are named by their `key`. A key the view does not have changes nothing. */
export interface SequenceFocus {
  closed: readonly string[];
  /** Only the messages of this lifeline, with those of its ports. */
  isolated: string | null;
}

/** Rows that stand as one: a visible row, or all those of a closed phase. */
interface RowGroup {
  phase: number | null;
  closed: boolean;
  members: number[];
  events: number[];
}

/** The position of each index that stays, among those that stay. */
function positions(stays: readonly boolean[]): (index: number) => number {
  let next = 0;
  const position = stays.map((stay) => (stay ? next++ : -1));
  return (index) => position[index];
}

export function focusSequence(model: SequenceModel, focus: SequenceFocus): SequenceModel {
  const { lifelines, events, messages, successions, phases, rows } = model;
  const closedKeys = new Set(focus.closed);
  const isolated = new Set(lifelines.flatMap(({ key, owner }, index) =>
    key === focus.isolated || (owner !== null && lifelines[owner].key === focus.isolated) ? [index] : []));
  if (isolated.size === 0 && !phases.some(({ key }) => closedKeys.has(key))) return model;

  /** The outermost closed phase that holds this one. */
  const closedAround = (phase: number | null): number | null => {
    let found: number | null = null;
    for (let at = phase; at !== null; at = phases[at].owner) if (closedKeys.has(phases[at].key)) found = at;
    return found;
  };
  const rowOf = new Map(rows.flatMap((row, index) => row.events.map((event) => [event, index] as const)));
  const lanes = messages.map(({ ends }) => ends.map((event) => events[event].lifeline));
  const inFocus = (lane: number) => isolated.size === 0 || isolated.has(lane);
  const isOpen = (event: number) => {
    const row = rowOf.get(event);
    return row !== undefined && closedAround(rows[row].phase) === null;
  };

  const messageStays = messages.map(({ ends }, index) => ends.every(isOpen) && lanes[index].some(inFocus));
  const withMessage = new Set(messages.flatMap(({ ends }) => ends));
  const eventStays = events.map(({ lifeline }, event) => !withMessage.has(event) && isOpen(event) && inFocus(lifeline));
  messages.forEach(({ ends }, index) => messageStays[index] && ends.forEach((event) => (eventStays[event] = true)));

  // Only the lifelines that what is open uses stay. With every phase closed, all do.
  const someOpen = phases.some((_, phase) => closedAround(phase) === null);
  const lifelineStays = lifelines.map((_, lane) => (isolated.size > 0 ? isolated.has(lane) : !someOpen));
  events.forEach(({ lifeline }, event) => eventStays[event] && (lifelineStays[lifeline] = true));
  lifelines.forEach(({ owner }, lane) => lifelineStays[lane] && owner !== null && (lifelineStays[owner] = true));

  const groups: RowGroup[] = [];
  rows.forEach((row, index) => {
    const closed = closedAround(row.phase);
    if (closed === null) {
      const left = row.events.filter((event) => eventStays[event]);
      if (left.length > 0) groups.push({ phase: row.phase, closed: false, members: [index], events: left });
      return;
    }
    const last = groups[groups.length - 1];
    if (last?.closed && last.phase === closed) last.members.push(index);
    else groups.push({ phase: closed, closed: true, members: [index], events: [] });
  });
  const lanesIn = ({ members }: RowGroup) => messages.flatMap(({ ends }, index) => (members.includes(rowOf.get(ends[0])!) ? [lanes[index]] : []));
  const shown = groups.filter((group) => !group.closed || isolated.size === 0 || lanesIn(group).some((ends) => ends.some(inFocus)));

  const lifelineAt = positions(lifelineStays);
  const eventAt = positions(eventStays);
  const phaseStays = phases.map(() => false);
  for (const { phase, closed } of shown) {
    for (let at = closed ? phases[phase!].owner : phase; at !== null; at = phases[at].owner) phaseStays[at] = true;
  }
  const phaseAt = positions(phaseStays);
  const ownerAt = (owner: number | null) => (owner === null ? null : phaseAt(owner));
  const bands: SequencePhaseBand[] = phases.filter((_, phase) => phaseStays[phase]).map((phase) => ({ ...phase, owner: ownerAt(phase.owner) }));
  /** The phase that each band is, and the events that a closed one stands for. */
  const standsFor = phases.flatMap((_, phase): { phase: number; held: number[] | null }[] => (phaseStays[phase] ? [{ phase, held: null }] : []));
  const phaseOf = (group: RowGroup): number | null => {
    if (!group.closed) return ownerAt(group.phase);
    // A phase that something else splits is closed in two pieces, each with what it holds.
    const held = lanesIn(group);
    const used = [...new Set(held.flat())].sort((one, other) => one - other);
    const phase = phases[group.phase!];
    standsFor.push({ phase: group.phase!, held: group.members.flatMap((row) => rows[row].events) });
    return bands.push({
      ...phase,
      owner: ownerAt(phase.owner),
      closed: { messages: held.length, lifelines: used.length, visible: used.filter((lane) => lifelineStays[lane]).map(lifelineAt) },
    }) - 1;
  };

  const order = orderOf(model);
  const held = (band: number) => standsFor[band].held ?? rows.flatMap((row) => {
    for (let at = row.phase; at !== null; at = phases[at].owner) if (at === standsFor[band].phase) return row.events;
    return [];
  });
  // A closed phase has no event to follow a line to, so an arrow also says what only its events do.
  const bandPrecedes = (earlier: number, later: number): boolean => {
    if (earlier === later || bands[earlier].owner !== bands[later].owner) return false;
    if (order.phasePrecedes(standsFor[earlier].phase, standsFor[later].phase)) return true;
    return (bands[earlier].closed !== null || bands[later].closed !== null)
      && held(earlier).every((one) => held(later).every((other) => order.precedes(one, other)));
  };
  const successionStays = successions.map(({ ends }) => ends.every((event) => eventStays[event]));
  const successionAt = positions(successionStays);
  const messageAt = positions(messageStays);
  const closingAt = (closing: SequenceConflict["closing"]): SequenceConflict["closing"] => {
    if (closing?.kind === "succession") return successionStays[closing.succession] ? { ...closing, succession: successionAt(closing.succession) } : null;
    if (closing?.kind === "message") return messageStays[closing.message] ? { ...closing, message: messageAt(closing.message) } : null;
    return closing;
  };
  const keptEvents = events.flatMap((_, event) => (eventStays[event] ? [event] : []));
  const kept = {
    events: keptEvents.map((event) => ({ ...events[event], lifeline: lifelineAt(events[event].lifeline), follows: [] as readonly number[] })),
    rows: shown.map((group) => ({ events: group.events.map(eventAt), phase: phaseOf(group) })),
    phases: bands,
  };
  const bandFollows = rightAfter(bands.length, bandPrecedes);
  bands.forEach((band, index) => (band.follows = bandFollows[index]));
  const byPhases = orderOf(kept);
  const eventFollows = rightAfter(keptEvents.length, (earlier, later) => order.precedes(keptEvents[earlier], keptEvents[later]));
  kept.events.forEach((event, later) => (event.follows = eventFollows[later].filter((earlier) => !byPhases.precedes(earlier, later))));
  return {
    frame: model.frame,
    lifelines: lifelines.filter((_, lane) => lifelineStays[lane]).map((lifeline) => ({ ...lifeline, owner: lifeline.owner === null ? null : lifelineAt(lifeline.owner) })),
    messages: messages.filter((_, index) => messageStays[index]).map((message) => ({ ...message, ends: [eventAt(message.ends[0]), eventAt(message.ends[1])] })),
    successions: successions.filter((_, index) => successionStays[index]).map((succession) => ({ ...succession, ends: [eventAt(succession.ends[0]), eventAt(succession.ends[1])] })),
    ...kept,
    contradictions: model.contradictions.map(({ closing, events: cycle }) => ({
      closing: closingAt(closing),
      events: cycle.filter((event) => eventStays[event]).map(eventAt),
    })),
  };
}

/** What the model sets no order with: the events, their messages, and the names of the two. */
export function unorderedWithMessage(model: SequenceModel, message: number): { events: number[]; messages: number[]; names: string[] } {
  const order = orderOf(model);
  const drawn = new Set(model.rows.flatMap(({ events }) => events));
  const { ends } = model.messages[message];
  const events = model.events.flatMap((_, event) => (drawn.has(event) && ends.some((end) => isFree(order, event, end)) ? [event] : []));
  const messages = model.messages.flatMap((other, index) => (index !== message && other.ends.some((end) => events.includes(end)) ? [index] : []));
  const told = new Set(messages.flatMap((index) => model.messages[index].ends));
  const alone = events.filter((event) => !told.has(event)).map((event) => model.events[event].name);
  return { events, messages, names: [...messages.map((index) => model.messages[index].name), ...alone].filter(Boolean) };
}

const isFree = (order: EventOrder, one: number, other: number) => one !== other && !order.precedes(one, other) && !order.precedes(other, one);

/** Where every other event stands against this message: before it is sent, after it is received, or
 * free against one of the two. One that is always between the two is in none. */
export function orderAroundMessage(model: SequenceModel, message: number): { before: number[]; after: number[]; free: number[] } {
  const order = orderOf(model);
  const { ends } = model.messages[message];
  const others = model.rows.flatMap(({ events }) => events).filter((other) => !ends.includes(other));
  return {
    before: others.filter((other) => order.precedes(other, ends[0])),
    after: others.filter((other) => order.precedes(ends[1], other)),
    free: unorderedWithMessage(model, message).events.filter((other) => !ends.includes(other)),
  };
}

/** Where every other event stands against this one. */
export function orderAround(model: SequenceModel, event: number): { before: number[]; after: number[]; free: number[] } {
  const order = orderOf(model);
  const others = model.rows.flatMap(({ events }) => events).filter((other) => other !== event);
  return {
    before: others.filter((other) => order.precedes(other, event)),
    after: others.filter((other) => order.precedes(event, other)),
    free: others.filter((other) => isFree(order, other, event)),
  };
}
