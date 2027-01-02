// Regenerates test/fixtures/*.view-input.json with the sysmvp CLI:
//   node scripts/update-fixtures.mjs [path/to/sysmvp] [name prefix]   (default: ../../target/debug/sysmvp, all)
// Absolute document URIs are rewritten to stable placeholders so fixtures are reproducible.
import { execFileSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { withStableUris } from "./fixture-uris.ts";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../../..");
const binary = process.argv[2] ?? path.join(root, "target/debug/sysmvp");

/** [fixture name, model directory relative to the repository, view qualified name]. */
const FIXTURES = [
  ["webshop-connections", "examples/webshop", "WebShopViews::connections"],
  ["webshop-checkout-pipeline", "examples/webshop", "WebShopViews::checkoutPipeline"],
  ["webshop-order-lifecycle", "examples/webshop", "WebShopViews::orderLifecycle"],
  ["webshop-requirements", "examples/webshop", "WebShopViews::requirements"],
  ["drone-missions", "examples/drone", "DroneViews::missions"],
  ["use-case-rental", "vscode/view-renderer/test/models/use-cases", "BikeRental::rental"],
  ["use-case-service", "vscode/view-renderer/test/models/use-cases", "BikeRental::service"],
  ["filters-mandatory", "vscode/view-renderer/test/models/filters", "Filters::mandatory"],
  ["filters-unknown", "vscode/view-renderer/test/models/filters", "Filters::unknown"],
  ["kettle-requirements", "vscode/view-renderer/test/models/requirements", "KettleRequirements::requirements"],
  ["dependency-keywords", "vscode/view-renderer/test/models/dependencies", "Dependencies::trace"],
  ["dependency-names", "vscode/view-renderer/test/models/dependency-names", "DependencyNames::trace"],
  ["dependency-names-ends", "vscode/view-renderer/test/models/dependency-names", "DependencyNames::severalEnds"],
  ["action-flow-fulfilment", "vscode/view-renderer/test/models/action-flow", "ActionFlow::fulfilment"],
  ["action-flow-details", "vscode/view-renderer/test/models/action-flow-details", "ActionFlowDetails::details"],
  ["action-flow-long-expressions", "vscode/view-renderer/test/models/action-flow-details", "ActionFlowDetails::longExpressions"],
  ["action-flow-long-subactions", "vscode/view-renderer/test/models/action-flow-details", "ActionFlowDetails::longSubactions"],
  ["action-flow-flow-labels", "vscode/view-renderer/test/models/action-flow-details", "ActionFlowDetails::flowLabels"],
  ["case-flows-use-case", "vscode/view-renderer/test/models/case-flows", "FerryCases::crossing"],
  ["case-flows-use-case-actions", "vscode/view-renderer/test/models/case-flows", "FerryCases::evacuation"],
  ["case-flows-case", "vscode/view-renderer/test/models/case-flows", "FerryCases::inquiry"],
  ["case-flows-analysis", "vscode/view-renderer/test/models/case-flows", "FerryCases::stability"],
  ["case-flows-verification", "vscode/view-renderer/test/models/case-flows", "FerryCases::stabilityTest"],
  ["case-flows-calculation", "vscode/view-renderer/test/models/case-flows", "FerryCases::fuelUse"],
  ["case-flows-step-of-action", "vscode/view-renderer/test/models/case-flows", "FerryCases::season"],
  ["general-structure", "vscode/view-renderer/test/models/general", "General::structure"],
  ["general-packages", "vscode/view-renderer/test/models/general", "General::fleet"],
  ["general-flows", "vscode/view-renderer/test/models/general-flows", "Greenhouse::exchanges"],
  ["packages-both-ways", "vscode/view-renderer/test/models/packages", "BikeWorkshop::bothWays"],
  ["packages-dot-elsewhere", "vscode/view-renderer/test/models/packages", "BikeWorkshop::dotElsewhere"],
  ["redefinition-drawn", "vscode/view-renderer/test/models/packages", "BikeWorkshop::redefinition"],
  ["redefinition-outside", "vscode/view-renderer/test/models/packages", "BikeWorkshop::redefinedOutside"],
  ["features-airfield", "vscode/view-renderer/test/models/features", "Airfield::airfield"],
  ["features-strip", "vscode/view-renderer/test/models/features", "Airfield::strip"],
  ["connections-conflicts", "vscode/view-renderer/test/models/conflicts", "KettleConflicts::conflictMap"],
  ["connections-mixed", "vscode/view-renderer/test/models/conflicts", "KettleConflicts::mixed"],
  ["solar-pump-station", "vscode/view-renderer/test/models/interconnection", "SolarPump::stationView"],
  ["parallel-interfaces-links", "vscode/view-renderer/test/models/parallel-interfaces", "HybridDrive::links"],
  ["bare-flows-circuits", "vscode/view-renderer/test/models/bare-flows", "Heating::circuits"],
  ["boundary-ports-handover", "vscode/view-renderer/test/models/boundary-ports", "BoundaryPorts::handover"],
  ["states-washer-cycle", "vscode/view-renderer/test/models/states", "States::washerCycle"],
  ["station-accepts", "vscode/view-renderer/test/models/notation", "WeatherStation::accepts"],
  ["station-modes", "vscode/view-renderer/test/models/notation", "WeatherStation::modes"],
  ["station-monitoring", "vscode/view-renderer/test/models/notation", "WeatherStation::monitoring"],
  ["station-choices", "vscode/view-renderer/test/models/notation", "WeatherStation::choices"],
  ["station-interior", "vscode/view-renderer/test/models/notation", "WeatherStation::interior"],
  ["lighting-airfield", "vscode/view-renderer/test/models/lighting", "Lighting::airfield"],
  ["lighting-take-picture", "vscode/view-renderer/test/models/lighting", "Lighting::takePicture"],
  ["lighting-structure", "vscode/view-renderer/test/models/lighting", "Lighting::structure"],
  ["lighting-wiring", "vscode/view-renderer/test/models/lighting", "Lighting::wiring"],
  ["satisfy-verdicts", "vscode/view-renderer/test/models/verdicts", "DroneVerdicts::requirements"],
  ["satisfy-arrows", "vscode/view-renderer/test/models/satisfies", "PumpSatisfies::arrows"],
  ["satisfy-compartments", "vscode/view-renderer/test/models/satisfies", "PumpSatisfies::compartments"],
  ["requirement-frames", "vscode/view-renderer/test/models/frames", "KettleFrames::frameArrows"],
  ["requirement-framers", "vscode/view-renderer/test/models/frames", "KettleFrames::framers"],
  ["requirement-frame-into-package", "vscode/view-renderer/test/models/frames", "KettleFrames::intoPackage"],
  ["trace-tree", "vscode/view-renderer/test/models/trace", "KettleTrace::shutOffTraceability"],
  ["trace-tree-compartments", "vscode/view-renderer/test/models/trace", "KettleTrace::withCompartments"],
  ["compartments-flows", "vscode/view-renderer/test/models/compartments", "Trips::flows"],
  ["compartments-cases", "vscode/view-renderer/test/models/compartments", "Trips::cases"],
  ["compartments-texts", "vscode/view-renderer/test/models/compartments", "Trips::texts"],
  ["compartments-modes", "vscode/view-renderer/test/models/compartments", "Trips::modes"],
  ["objectives-usages", "vscode/view-renderer/test/models/objectives", "Kiosk::usages"],
  ["objectives-definition", "vscode/view-renderer/test/models/objectives", "Kiosk::withDefinition"],
  ["objectives-texts", "vscode/view-renderer/test/models/objectives", "Kiosk::texts"],
  ["identifiers-general", "vscode/view-renderer/test/models/identifiers", "Kiosk::everything"],
  ["identifiers-action-flow", "vscode/view-renderer/test/models/identifiers", "Kiosk::selling"],
  ["identifiers-states", "vscode/view-renderer/test/models/identifiers", "Kiosk::modeStates"],
  ["identifiers-interconnection", "vscode/view-renderer/test/models/identifiers", "Kiosk::inside"],
  ["identifiers-trace", "vscode/view-renderer/test/models/identifiers", "Kiosk::speedTrace"],
  ["trace-arrows", "vscode/view-renderer/test/models/trace", "KettleTrace::arrows"],
  ["station-metadata", "vscode/view-renderer/test/models/tables", "StationTables::TableViews::cards"],
  // A Sequence View has a layout of its own, and a Grid View is a table: their fixtures live apart
  // from those of the views that share the scene.
  ["sequence/alarm-call", "vscode/view-renderer/test/models/sequence", "AlarmCall::alarmCallView"],
  ["sequence/readings-in-any-order", "vscode/view-renderer/test/models/sequence", "BedsideRound::hourlyRoundView"],
  ["sequence/crossing-messages", "vscode/view-renderer/test/models/sequence", "SatellitePass::crossingView"],
  ["sequence/use-case-ports", "vscode/view-renderer/test/models/sequence", "CarCharging::chargeCarView"],
  ["sequence/twelve-lifelines", "vscode/view-renderer/test/models/sequence", "AutolandApproach::automaticLandingView"],
  ["sequence/phases", "vscode/view-renderer/test/models/sequence", "SatelliteLaunch::launchToOrbitView"],
  ["sequence/contradiction", "vscode/view-renderer/test/models/sequence", "TrainDoors::departureView"],
  ["sequence/events-without-message", "vscode/view-renderer/test/models/sequence-events", "LibraryLoan::borrowView"],
  ["sequence/free-event-between", "vscode/view-renderer/test/models/sequence-order", "TankFilling::fillTankView"],
  ["grid/kettle-needs", "vscode/view-renderer/test/models/grid", "KettleTrace::TraceViews::needsToRequirements"],
  ["grid/kettle-design", "vscode/view-renderer/test/models/grid", "KettleTrace::TraceViews::requirementsToDesign"],
  ["grid/drone-verdicts", "vscode/view-renderer/test/models/verdicts", "DroneVerdicts::matrix"],
  ["grid/kettle-tests", "vscode/view-renderer/test/models/grid", "KettleTrace::TraceViews::requirementsToTests"],
  ["grid/kettle-refinement", "vscode/view-renderer/test/models/grid", "KettleTrace::TraceViews::functionsToUseCases"],
  ["grid/kettle-overview", "vscode/view-renderer/test/models/grid-overview", "KettleOverview::overview"],
  ["grid/kettle-exclusions", "vscode/view-renderer/test/models/grid-overview", "KettleOverview::withExclusions"],
  ["grid/kettle-concerns", "vscode/view-renderer/test/models/grid-square", "KettleConcerns::conflicts"],
  ["grid/kettle-no-columns", "vscode/view-renderer/test/models/grid-square", "KettleConcerns::noColumns"],
  ["grid/kettle-conflicts", "vscode/view-renderer/test/models/conflicts", "KettleConflicts::conflictMatrix"],
  ["grid/kettle-conflicts-derivation", "vscode/view-renderer/test/models/conflicts", "KettleConflicts::requirementMatrix"],
  ["grid/kettle-conflicts-table", "vscode/view-renderer/test/models/conflicts", "KettleConflicts::conflictTable"],
  ["grid/kettle-frames", "vscode/view-renderer/test/models/frames", "KettleFrames::needsToConcerns"],
  ["grid/kettle-frames-usages", "vscode/view-renderer/test/models/frames", "KettleFrames::needsToConcernUsages"],
  ["grid/kettle-table", "vscode/view-renderer/test/models/grid", "KettleTrace::TraceViews::requirementTable"],
  ["grid/station-figures", "vscode/view-renderer/test/models/tables", "StationTables::TableViews::figures"],
  ["grid/station-decisions", "vscode/view-renderer/test/models/tables", "StationTables::TableViews::decisions"],
];

const repositoryUri = pathToFileURL(root).href;

const out = path.join(here, "../test/fixtures");
mkdirSync(out, { recursive: true });
for (const [name, model, view] of FIXTURES.filter(([name]) => name.startsWith(process.argv[3] ?? ""))) {
  const json = execFileSync(binary, ["diagram", path.join(root, model), "--view", view, "--format", "view-input"], { encoding: "utf8", maxBuffer: 64 << 20 });
  const input = JSON.parse(withStableUris(json, repositoryUri));
  // The digest commits to the machine's absolute paths; the renderer never reads it.
  input.product.modelDigest = "fixture";
  const file = path.join(out, `${name}.view-input.json`);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, `${JSON.stringify(input, null, 1)}\n`);
  console.log(`wrote ${name}`);
}
