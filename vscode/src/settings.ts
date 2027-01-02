import * as vscode from "vscode";

/** The section SysMVP's settings live in and are written to. */
export const SETTINGS_SECTION = "sysmvp";

/** A setting's value, or the default package.json declares for it. */
export function getSetting<T>(key: string): T | undefined {
  return vscode.workspace.getConfiguration(SETTINGS_SECTION).get<T>(key);
}

/** Whether a change touches the setting. */
export function settingChanged(event: vscode.ConfigurationChangeEvent, key: string): boolean {
  return event.affectsConfiguration(`${SETTINGS_SECTION}.${key}`);
}
