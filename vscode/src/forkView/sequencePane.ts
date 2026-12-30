// The part of the panel that only a Sequence View has: what the reader closes, isolates and
// selects, the heads that stay in sight while the lifelines scroll, and the line under the canvas
// that tells what the selection means.
import {
  buildSequence,
  DEFAULT_SEQUENCE_OPTIONS,
  drawSequence,
  focusSequence,
  orderAround,
  unorderedWithMessage,
  type SequenceDrawing,
  type SequenceModel,
  type SequenceOptions,
  type SequenceSvgOptions,
  type ViewInput,
} from "../../view-renderer/src/index.ts";

export interface SequenceControls {
  stage: HTMLElement;
  names: HTMLButtonElement;
  phases: HTMLButtonElement;
  isolate: HTMLButtonElement;
  about: HTMLElement;
}

export interface SequenceHost {
  load(): SequenceOptions | undefined;
  save(options: SequenceOptions): void;
  /** Lays the view out again, after the reader chose what to see. */
  redraw(place: SequencePlace): void;
}

/** Where a new layout stands on the canvas: from its start, as a view that opens; where the last
 * one was; or with the element this selector finds where it was: its top at the same height, or its
 * centre at the same place. */
export type SequencePlace = "start" | "same" | { keep: string; by: "top" | "centre" };

/** What the reader follows, by the key of its declaration. An event is in the options instead: it
 * is drawn, and so an exported image has it too. */
type Selection = { message: string } | { lifeline: string } | undefined;

/** The room over the heads when they hold on to the top of the canvas, and beside a label that
 * moved into sight, in pixels. */
const MARGIN = 8;
/** At most this many names in the line under the canvas. */
const NAMES_TOLD = 5;

const SVG = "http://www.w3.org/2000/svg";
const clamp = (value: number, least: number, most: number) => Math.min(Math.max(value, least), Math.max(least, most));

export class SequencePane {
  private readonly controls: SequenceControls;
  private readonly host: SequenceHost;
  private options: SequenceOptions;
  private whole: SequenceModel | undefined;
  private drawing: SequenceDrawing | undefined;
  private selection: Selection;
  private slides: { element: Element; span: number[] }[] = [];

  constructor(controls: SequenceControls, host: SequenceHost) {
    this.controls = controls;
    this.host = host;
    this.options = { ...DEFAULT_SEQUENCE_OPTIONS, ...host.load(), event: null };
    controls.names.addEventListener("click", () => this.choose({ names: this.options.names === "all" ? "telling" : "all" }, "same"));
    controls.phases.addEventListener("click", () => {
      const keys = this.phaseKeys();
      const others = this.options.closed.filter((key) => !keys.includes(key));
      this.choose({ closed: this.allClosed() ? others : [...others, ...keys] }, "start");
    });
    controls.isolate.addEventListener("click", () => {
      if (this.isolated()) this.choose({ isolated: null }, "start");
      else if (this.selection && "lifeline" in this.selection) this.choose({ isolated: this.selection.lifeline }, "start");
    });
  }

  /** Lays out the view as the reader chose to see it. */
  show(input: ViewInput, options: SequenceSvgOptions): SequenceDrawing {
    this.whole = buildSequence(input);
    this.drawing = this.draw(options);
    return this.drawing;
  }

  /** The same view again, in another theme or for a page. */
  draw(options: SequenceSvgOptions): SequenceDrawing {
    if (!this.whole) throw new Error("No Sequence View to draw.");
    return drawSequence(this.whole, { ...options, view: this.options });
  }

  /** The view on screen is of another kind, or there is none. */
  hide(): void {
    this.whole = undefined;
    this.drawing = undefined;
    this.slides = [];
    this.refresh();
  }

  /** The drawing is new on the stage. */
  painted(): void {
    if (!this.drawing) return;
    this.slides = Array.from(this.controls.stage.querySelectorAll(".vr-slides"), (element) => ({
      element,
      span: (element.getAttribute("data-span") ?? "").split(" ").map(Number),
    }));
    const { content, width } = this.drawing;
    const ground = document.createElementNS(SVG, "rect");
    ground.setAttribute("class", "fv-heads-ground");
    const inside = content.left - 9;
    ground.setAttribute("x", String(-inside));
    ground.setAttribute("width", String(width - 2 * (content.left - inside)));
    ground.setAttribute("height", String(content.heads));
    this.controls.stage.querySelector(".vr-heads")?.prepend(ground);
    this.refresh();
  }

  /** Keeps the heads and the labels in sight of a canvas of this size. */
  follow(view: { x: number; y: number; scale: number }, canvas: { width: number; height: number }): void {
    if (!this.drawing) return;
    const { content, height } = this.drawing;
    const margin = MARGIN / view.scale;
    const heads = this.controls.stage.querySelector(".vr-heads");
    // Heads that would fill the canvas stay where they are.
    const holds = content.heads * view.scale < canvas.height / 2;
    const down = holds ? clamp(-view.y / view.scale - content.top + margin, 0, height - content.top - 2 * content.heads) : 0;
    heads?.setAttribute("transform", `translate(0 ${down})`);
    const ground = heads?.querySelector(".fv-heads-ground");
    ground?.setAttribute("y", String(-margin));
    ground?.setAttribute("height", String(content.heads + margin));
    ground?.classList.toggle("fv-on", down > 0);

    const from = -view.x / view.scale - content.left + margin;
    const to = from + canvas.width / view.scale - 2 * margin;
    for (const { element, span: [left, right, low, high] } of this.slides) {
      const move = left < from ? clamp(from - left, 0, high - right) : right > to ? -clamp(right - to, 0, left - low) : 0;
      if (move === 0) element.removeAttribute("transform");
      else element.setAttribute("transform", `translate(${move} 0)`);
    }
  }

  /**
   * What a click on an element of the drawing does here. `true` when it closed or opened a phase
   * and does nothing else: any other click also opens a declaration.
   */
  click(target: Element): boolean {
    if (!this.drawing) return false;
    const element = target.closest("[data-node], [data-phase], [data-event]");
    const phase = element?.getAttribute("data-phase");
    if (phase) {
      const { closed } = this.options;
      const next = closed.includes(phase) ? closed.filter((key) => key !== phase) : [...closed, phase];
      this.choose({ closed: next }, { keep: `[data-phase="${CSS.escape(phase)}"]`, by: "top" });
      return true;
    }
    const event = element?.getAttribute("data-event") ?? null;
    const marked = event ?? this.options.event;
    if (marked !== null) {
      this.selection = undefined;
      this.choose({ event: event === this.options.event ? null : event }, { keep: `[data-event="${CSS.escape(marked)}"] > :first-child`, by: "centre" });
      if (event !== null) return false;
    }
    const node = Number(element?.getAttribute("data-node") ?? Number.NaN);
    const { messages, lifelines } = this.drawing.model;
    const message = messages.find((entry) => entry.node === node);
    const lifeline = lifelines.find((entry) => entry.node === node);
    this.selection = message ? { message: message.key } : lifeline ? { lifeline: lifeline.key } : undefined;
    this.refresh();
    return false;
  }

  private choose(change: Partial<SequenceOptions>, place: SequencePlace): void {
    this.options = { ...this.options, ...change };
    this.host.save(this.options);
    this.host.redraw(place);
  }

  private phaseKeys(): string[] {
    return (this.whole?.phases ?? []).map(({ key }) => key);
  }

  private allClosed(): boolean {
    return this.phaseKeys().every((key) => this.options.closed.includes(key));
  }

  private isolated(): boolean {
    return !!this.whole?.lifelines.some(({ key }) => key === this.options.isolated);
  }

  private chosen(model: SequenceModel): number {
    return this.options.event === null ? -1 : model.events.findIndex(({ key }) => key === this.options.event);
  }

  private refresh(): void {
    const { stage, names, phases, isolate, about } = this.controls;
    const shown = !!this.whole;
    names.hidden = !shown;
    // The events around a chosen one all have their names.
    const chosen = this.drawing ? this.chosen(this.drawing.model) : -1;
    names.setAttribute("aria-pressed", String(this.options.names === "all" || chosen >= 0));
    names.disabled = chosen >= 0;
    phases.hidden = this.phaseKeys().length === 0;
    phases.textContent = this.allClosed() ? "Expand all" : "Collapse all";
    isolate.hidden = !shown;
    isolate.textContent = this.isolated() ? "Show all lifelines" : "Isolate lifeline";
    isolate.disabled = !this.isolated() && !(this.selection && "lifeline" in this.selection);
    about.hidden = !shown;
    stage.querySelectorAll(".fv-chosen, .fv-dim, .fv-open").forEach((marked) => marked.classList.remove("fv-chosen", "fv-dim", "fv-open"));
    if (this.whole && this.drawing) about.replaceChildren(...this.mark(this.whole, this.drawing.model, this.selection));
  }

  /** Marks what is selected in the drawing and says what it means. */
  private mark(whole: SequenceModel, model: SequenceModel, selection: Selection): (string | Node)[] {
    const mark = (selector: string, name: string) => this.controls.stage.querySelectorAll(selector).forEach((element) => element.classList.add(name));
    const strong = (text: string) => Object.assign(document.createElement("strong"), { textContent: text });
    const laneOf = (event: number) => model.lifelines[model.events[event].lifeline];

    const chosen = this.chosen(model);
    if (chosen >= 0) {
      const { before, after, free } = orderAround(model, chosen);
      const count = (some: number[], what: string) => (some.length === 0 ? [] : [`${plural(some.length, "event")} ${what}`]);
      const told = [...count(before, "always before it"), ...count(after, "always after it"), ...count(free, "free, before or after it")];
      return [strong(model.events[chosen].name || "This event"), `, on ${laneOf(chosen).name}: ${told.join(", ") || "the only event here"}. An exported image shows the same marks.`];
    }
    const index = selection && "message" in selection ? model.messages.findIndex(({ key }) => key === selection.message) : -1;
    if (index >= 0) {
      const { node, name, ends } = model.messages[index];
      const open = unorderedWithMessage(model, index);
      mark(`.vr-message[data-node="${node}"]`, "fv-chosen");
      for (const event of open.events) mark(`.vr-event[data-event="${CSS.escape(model.events[event].key)}"]`, "fv-open");
      for (const other of open.messages) mark(`.vr-message[data-node="${model.messages[other].node}"]`, "fv-open");
      const more = open.names.length - NAMES_TOLD;
      const named = more > 0 ? [...open.names.slice(0, NAMES_TOLD), `${more} more`] : open.names;
      const told = [named.slice(0, -1).join(", "), named[named.length - 1]].filter(Boolean).join(" or ") || "what is marked";
      const order = open.events.length === 0
        ? "Its order with everything else in the view is set."
        : `The model does not order it with ${told}.`;
      return [strong(name || "This message"), `, from ${laneOf(ends[0]).name} to ${laneOf(ends[1]).name}. ${order}`];
    }
    const lane = selection && "lifeline" in selection ? model.lifelines.findIndex(({ key }) => key === selection.lifeline) : -1;
    if (lane >= 0) {
      const { node, name, key } = model.lifelines[lane];
      const own = new Set(focusSequence(whole, { closed: [], isolated: key }).messages.map((message) => message.key));
      mark(`.vr-heads [data-node="${node}"]`, "fv-chosen");
      for (const message of model.messages) if (!own.has(message.key)) mark(`.vr-message[data-node="${message.node}"]`, "fv-dim");
      return [strong(name), ` takes part in ${own.size} of ${plural(whole.messages.length, "message")}.${this.isolated() ? "" : " Isolate it to hide the rest."}`];
    }
    const part = (some: number, all: number, what: string) => (some === all ? plural(all, what) : `${some} of ${plural(all, what)}`);
    const counts = `${part(model.lifelines.length, whole.lifelines.length, "lifeline")}, ${part(model.messages.length, whole.messages.length, "message")}.`;
    return [`${counts} Select an event or a message to see its order, or a lifeline to follow it.`];
  }
}

function plural(count: number, what: string): string {
  return `${count} ${what}${count === 1 ? "" : "s"}`;
}
