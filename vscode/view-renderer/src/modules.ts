// The default module set. Order matters only where two modules register the same key: the later
// one wins, and later element and edge notations are asked first.
import { coreModule } from "./core.ts";
import { Registry } from "./registry.ts";
import { generalModule } from "./kinds/general.ts";
import { interconnectionModule } from "./kinds/interconnection.ts";
import { actionFlowModule } from "./kinds/action-flow.ts";
import { stateTransitionModule } from "./kinds/state-transition.ts";
import { useCaseModule } from "./notations/use-case.ts";
import { connectionModule } from "./notations/connection.ts";
import { requirementModule } from "./notations/requirement.ts";

export function createDefaultRegistry(): Registry {
  return new Registry()
    .use(coreModule)
    .use(generalModule)
    .use(interconnectionModule)
    .use(actionFlowModule)
    .use(stateTransitionModule)
    .use(connectionModule)
    .use(useCaseModule)
    .use(requirementModule);
}
