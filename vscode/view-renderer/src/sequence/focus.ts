// What is left of a large Sequence View when the reader closes phases or isolates a lifeline. The
// result is a smaller model that is laid out like any other. The order between what stays is that
// of the product: rows that were not next to each other keep what the model says about them.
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
  const phaseOf = (group: RowGroup): number | null => {
    if (!group.closed) return ownerAt(group.phase);
    // A phase that something else splits is closed in two pieces, each with what it holds.
    const held = lanesIn(group);
    const used = [...new Set(held.flat())].sort((one, other) => one - other);
    const phase = phases[group.phase!];
    return bands.push({
      ...phase,
      owner: ownerAt(phase.owner),
      closed: { messages: held.length, lifelines: used.length, visible: used.filter((lane) => lifelineStays[lane]).map(lifelineAt) },
    }) - 1;
  };

  const without = rows.map(({ unorderedWith }) => new Set(unorderedWith));
  const isUnordered = (above: number, below: number) => shown[above].members.some((one) => shown[below].members.some((other) => without[other].has(one)));
  const successionStays = successions.map(({ ends }) => ends.every((event) => eventStays[event]));
  const successionAt = positions(successionStays);
  const messageAt = positions(messageStays);
  const closingAt = (closing: SequenceConflict["closing"]): SequenceConflict["closing"] => {
    if (closing?.kind === "succession") return successionStays[closing.succession] ? { ...closing, succession: successionAt(closing.succession) } : null;
    if (closing?.kind === "message") return messageStays[closing.message] ? { ...closing, message: messageAt(closing.message) } : null;
    return closing;
  };
  return {
    frame: model.frame,
    lifelines: lifelines.filter((_, lane) => lifelineStays[lane]).map((lifeline) => ({ ...lifeline, owner: lifeline.owner === null ? null : lifelineAt(lifeline.owner) })),
    events: events.filter((_, event) => eventStays[event]).map((event) => ({ ...event, lifeline: lifelineAt(event.lifeline) })),
    messages: messages.filter((_, index) => messageStays[index]).map((message) => ({ ...message, ends: [eventAt(message.ends[0]), eventAt(message.ends[1])] })),
    successions: successions.filter((_, index) => successionStays[index]).map((succession) => ({ ...succession, ends: [eventAt(succession.ends[0]), eventAt(succession.ends[1])] })),
    rows: shown.map((group, below) => ({
      events: group.events.map(eventAt),
      phase: phaseOf(group),
      unorderedWith: shown.slice(0, below).flatMap((_, above) => (isUnordered(above, below) ? [above] : [])),
    })),
    phases: bands,
    stretches: model.stretches.flatMap(({ first, last }) => {
      const inside = shown.flatMap(({ members }, index) => (members.some((row) => row >= first && row <= last) ? [index] : []));
      const pairs = inside.flatMap((below, index) => inside.slice(0, index).map((above) => isUnordered(above, below)));
      return pairs.includes(true) ? [{ first: inside[0], last: inside[inside.length - 1], unordered: !pairs.includes(false) }] : [];
    }),
    contradictions: model.contradictions.map(({ closing, events: cycle }) => ({
      closing: closingAt(closing),
      events: cycle.filter((event) => eventStays[event]).map(eventAt),
    })),
  };
}

/** What the model sets no order with: the rows, the messages, and the names of what happens there. */
export function unorderedWithMessage(model: SequenceModel, message: number): { rows: number[]; messages: number[]; names: string[] } {
  const rowOf = (event: number) => model.rows.findIndex((row) => row.events.includes(event));
  const own = model.messages[message].ends.map(rowOf);
  const open = (one: number, other: number) => model.rows[Math.max(one, other)].unorderedWith.includes(Math.min(one, other));
  const rows = model.rows.flatMap((_, row) => (!own.includes(row) && own.some((at) => open(row, at)) ? [row] : []));
  const messages = model.messages.flatMap(({ ends }, index) => {
    // Two messages that share a row without sharing an event cross in transit.
    const crosses = ends.some((event) => own.includes(rowOf(event))) && !ends.some((event) => model.messages[message].ends.includes(event));
    return crosses || ends.some((event) => rows.includes(rowOf(event))) ? [index] : [];
  });
  const told = new Set(messages.flatMap((index) => model.messages[index].ends));
  const alone = rows.flatMap((row) => model.rows[row].events.filter((event) => !told.has(event)).map((event) => model.events[event].name));
  return { rows, messages, names: [...messages.map((index) => model.messages[index].name), ...alone].filter(Boolean) };
}
