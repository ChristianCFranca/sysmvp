// The traceability view window's page: it presents the choice and counts what it takes in. Names
// and texts of the model only ever become text nodes.
import type { TraceScopeDocument } from "../generated/traceability-map/TraceScopeDocument";
import type { TraceSideName } from "../generated/traceability-map/TraceSideName";
import {
  DEFAULT_CHOICE,
  depthChoice,
  depthOf,
  elementCount,
  fittingHow,
  isReadable,
  levelsShown,
  sideCount,
  startingChoice,
  titleOf,
  withLevels,
  type TraceViewChoice,
} from "./traceViewChoice";
import type { TraceViewHostMessage, TraceViewWebviewMessage } from "./traceViewProtocol";

declare function acquireVsCodeApi(): { postMessage(message: TraceViewWebviewMessage): void };

const vscode = acquireVsCodeApi();
const byId = <T extends HTMLElement = HTMLElement>(id: string) => document.getElementById(`tv-${id}`) as T;
const input = (id: string) => byId<HTMLInputElement>(id);
const button = (id: string) => byId<HTMLButtonElement>(id);
const counted = (count: number, noun: string) => `${count} ${noun}${count === 1 ? "" : "s"}`;
const SIDES: readonly TraceSideName[] = ["why", "how"];

const form = byId<HTMLFormElement>("form");
const reading = byId("reading");
const name = input("name");

let scope: TraceScopeDocument | undefined;
let choice: TraceViewChoice = DEFAULT_CHOICE;
let creating = false;
let gone = false;
/** The last answer that nothing was declared, or that the trace could not be read. */
let refusal: { text: string; kept: boolean } | undefined;
/** The level field being typed in: its text is the reader's until they are done. */
let typing: HTMLInputElement | undefined;

function change(next: Partial<TraceViewChoice>): void {
  choice = { ...choice, ...next };
  draw();
}

function setLevels(side: TraceSideName, levels: number): void {
  if (!scope || !Number.isFinite(levels)) return draw();
  choice = withLevels(choice, side, Math.max(1, Math.min(depthOf(scope.reach, side), Math.round(levels))));
  draw();
}

function refuse(text: string, kept = false): void {
  refusal = text ? { text, kept } : undefined;
  draw();
  if (refusal) byId("error").scrollIntoView({ block: "nearest" });
}

/** Out of use but still where the keyboard is, unlike with `disabled`. */
function setUsable(target: HTMLButtonElement, usable: boolean): void {
  target.setAttribute("aria-disabled", String(!usable));
}

function drawSide(side: TraceSideName, { reach }: TraceScopeDocument): void {
  const { shown, everything } = choice[side];
  const depth = depthOf(reach, side);
  const on = shown && depth > 0;
  // Out of reach until the side is on; the depth stays legible.
  const levels = Math.min(choice[side].levels, Math.max(depth, 1));
  byId(side).classList.toggle("tv-off", !on);
  input(`${side}-shown`).checked = on;
  input(`${side}-shown`).disabled = depth === 0;
  byId(`${side}-count`).textContent = depth === 0 ? "nothing here" : counted(sideCount(reach, choice, side), "element");
  input(`${side}-all`).checked = everything;
  input(`${side}-exact`).checked = !everything;
  input(`${side}-all`).disabled = input(`${side}-exact`).disabled = !on;
  const field = input(`${side}-levels`);
  if (typing !== field) field.value = String(levels);
  field.disabled = !on;
  field.setAttribute("aria-valuenow", String(levels));
  field.setAttribute("aria-valuemax", String(Math.max(depth, 1)));
  button(`${side}-less`).disabled = button(`${side}-more`).disabled = !on;
  setUsable(button(`${side}-less`), on && levels > 1);
  setUsable(button(`${side}-more`), on && levels < depth);
  byId(`${side}-of`).textContent = depth === 0 ? "levels" : `of ${counted(depth, "level")}`;
}

function draw(): void {
  if (!scope) return;
  const { reach } = scope;
  SIDES.forEach((side) => drawSide(side, scope as TraceScopeDocument));
  const neighbours = sideCount(reach, choice, "related");
  input("related-shown").checked = choice.related && neighbours > 0;
  input("related-shown").disabled = neighbours === 0;
  byId("related").classList.toggle("tv-off", !choice.related || neighbours === 0);
  byId("related-count").textContent = neighbours === 0 ? "nothing here" : counted(neighbours, "element");
  input("brief").checked = choice.brief;

  const total = elementCount(reach, choice);
  const alone = total === 1;
  const readable = isReadable(reach, choice);
  byId("total").textContent = counted(total, "element");
  byId("fit").textContent = alone ? "Only the element itself" : readable ? "Readable at full screen" : "Needs zoom to read";
  byId("fit").classList.toggle("tv-large", !readable);
  const fitting = fittingHow(reach, choice);
  const fit = button("fit-how");
  // The keyboard stays in the window when the button it is on goes.
  if (fitting === undefined && document.activeElement === fit) button("create").focus();
  fit.hidden = fitting === undefined;
  fit.textContent = fitting === undefined ? "" : `Make it readable: How to ${counted(fitting, "level")}`;
  const unnamed = reach.filter((element) => !element.named).length;
  byId("unnamed").hidden = unnamed === 0;
  byId("unnamed").textContent = unnamed === 1
    ? "1 element of this trace has no name, so no view can show it on its own."
    : `${unnamed} elements of this trace have no name, so no view can show them on their own.`;

  const impossible = gone ? "This element is no longer in the model."
    : scope.viewName === null ? "No view of this element can be written: it has no name to expose it by, or belongs to a library."
      : "";
  const text = impossible || (refusal?.text ?? "");
  // Written only when it changes: an alert is read aloud each time it is.
  if (byId("error").textContent !== text) byId("error").textContent = text;
  byId("error").hidden = !text;
  setUsable(button("create"), !creating && !alone && !impossible);
  button("create").textContent = creating ? "Creating…" : "Create View";
}

function show(next: TraceScopeDocument | null, fresh: boolean): void {
  reading.hidden = true;
  if (!next) {
    gone = true;
    if (!scope || fresh) {
      scope = undefined;
      form.hidden = true;
      reading.textContent = "This element is no longer in the model.";
      reading.hidden = false;
      return;
    }
    return draw();
  }
  // A name the reader did not change follows the one proposed.
  const proposed = fresh || !scope || name.value === (scope.viewName ?? "");
  if (fresh || !refusal?.kept) refusal = undefined;
  gone = false;
  scope = next;
  if (proposed) name.value = next.viewName ?? "";
  name.placeholder = next.viewName ?? "";
  byId("keyword").textContent = next.element.kind;
  byId("element").textContent = titleOf(next.element);
  byId("doc").textContent = next.element.doc ?? "";
  if (fresh) {
    choice = startingChoice(next.reach);
    creating = false;
    typing = undefined;
  }
  form.hidden = false;
  draw();
  if (fresh) {
    name.focus();
    name.select();
  }
}

for (const side of SIDES) {
  input(`${side}-shown`).addEventListener("change", (event) =>
    change({ [side]: { ...choice[side], shown: (event.target as HTMLInputElement).checked } }));
  input(`${side}-all`).addEventListener("change", () => change({ [side]: { ...choice[side], everything: true } }));
  input(`${side}-exact`).addEventListener("change", () => setLevels(side, choice[side].levels));
  const step = (by: number) => {
    if (scope) setLevels(side, Math.min(choice[side].levels, depthOf(scope.reach, side)) + by);
  };
  button(`${side}-less`).addEventListener("click", () => step(-1));
  button(`${side}-more`).addEventListener("click", () => step(1));
  const field = input(`${side}-levels`);
  const typed = () => setLevels(side, /^\s*\d+\s*$/.test(field.value) ? Number(field.value) : NaN);
  field.addEventListener("input", () => {
    typing = field;
    typed();
  });
  const done = () => {
    typing = undefined;
    typed();
  };
  field.addEventListener("change", done);
  field.addEventListener("blur", () => typing === field && done());
  field.addEventListener("keydown", (event) => {
    if (event.key !== "ArrowUp" && event.key !== "ArrowDown") return;
    event.preventDefault();
    typing = undefined;
    step(event.key === "ArrowUp" ? 1 : -1);
  });
}
input("related-shown").addEventListener("change", (event) => change({ related: (event.target as HTMLInputElement).checked }));
input("brief").addEventListener("change", (event) => change({ brief: (event.target as HTMLInputElement).checked }));
button("fit-how").addEventListener("click", () => {
  const levels = scope && fittingHow(scope.reach, choice);
  if (levels) setLevels("how", levels);
});
name.addEventListener("input", () => refusal && refuse(""));
button("cancel").addEventListener("click", () => vscode.postMessage({ type: "cancel" }));
document.addEventListener("keydown", (event) => {
  if (event.key === "Escape" && !event.isComposing) vscode.postMessage({ type: "cancel" });
});
form.addEventListener("submit", (event) => {
  event.preventDefault();
  if (!scope || creating) return;
  // Enter in a level field submits before the field reports its change.
  const field = document.activeElement;
  if (field instanceof HTMLInputElement && field.role === "spinbutton") field.dispatchEvent(new Event("change"));
  if (button("create").getAttribute("aria-disabled") === "true") return byId("error").scrollIntoView({ block: "nearest" });
  creating = true;
  refuse("");
  vscode.postMessage({
    type: "create",
    request: {
      name: name.value.trim(),
      why: depthChoice(scope.reach, choice, "why"),
      how: depthChoice(scope.reach, choice, "how"),
      related: choice.related,
      compartments: !choice.brief,
    },
  });
});

window.addEventListener("message", ({ data }: MessageEvent<TraceViewHostMessage>) => {
  switch (data.type) {
    case "scope":
      return show(data.scope, data.fresh);
    case "refused":
      creating = false;
      return refuse(data.text, data.kept);
    case "problem":
      if (!form.hidden) return refuse(data.text);
      reading.textContent = data.text;
  }
});
vscode.postMessage({ type: "ready" });
