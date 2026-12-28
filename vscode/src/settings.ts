import * as vscode from "vscode";

/** The section SysMVP's settings live in and are written to. */
export const SETTINGS_SECTION = "sysmvp";

/** Sections the same settings had before, still read so that existing settings keep working. */
const FORMER_SECTIONS = ["spec42", "sysml-language-server"];

function isSet(configuration: vscode.WorkspaceConfiguration, key: string): boolean {
  const values = configuration.inspect(key);
  return (
    values?.globalValue !== undefined ||
    values?.workspaceValue !== undefined ||
    values?.workspaceFolderValue !== undefined
  );
}

/** A setting's value: the one set under `sysmvp`, else the one set under a former section, else
 * the default. The first section that sets the key decides alone; values are not merged. */
export function getSetting<T>(key: string): T | undefined {
  const current = vscode.workspace.getConfiguration(SETTINGS_SECTION);
  const owner = [
    current,
    ...FORMER_SECTIONS.map((section) => vscode.workspace.getConfiguration(section)),
  ].find((configuration) => isSet(configuration, key));
  return (owner ?? current).get<T>(key);
}

/** Whether a change touches the setting, under its current name or a former one. */
export function settingChanged(event: vscode.ConfigurationChangeEvent, key: string): boolean {
  return [SETTINGS_SECTION, ...FORMER_SECTIONS].some((section) =>
    event.affectsConfiguration(`${section}.${key}`)
  );
}
