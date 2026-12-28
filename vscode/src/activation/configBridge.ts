import * as vscode from "vscode";
import { kparLibraryDefaults } from "../generated/kparLibrariesDefaults";
import { STANDARD_LIBRARY_DEFAULTS } from "../generated/standardLibraryDefaults";
import { getSetting } from "../settings";

export type StandardLibraryConfig = {
  version: string;
  format: string;
  contentPath: string;
};

export type DomainLibrariesConfig = {
  version: string;
  format: string;
  contentPath: string;
};

export function getConfigString(key: string): string | undefined {
  return getSetting<string>(key);
}

export function getConfigStringArray(key: string): string[] | undefined {
  return getSetting<string[]>(key);
}

export function getConfigBoolean(key: string, defaultValue: boolean): boolean {
  return getSetting<boolean>(key) ?? defaultValue;
}

export function getConfigNumber(key: string, defaultValue: number): number {
  return getSetting<number>(key) ?? defaultValue;
}

export function getStandardLibraryConfig(): StandardLibraryConfig {
  return {
    version: STANDARD_LIBRARY_DEFAULTS.version,
    format: STANDARD_LIBRARY_DEFAULTS.format,
    contentPath: STANDARD_LIBRARY_DEFAULTS.contentPath,
  };
}

export function getDisabledLibraries(): string[] {
  return getConfigStringArray("disabledLibraries") ?? [];
}

export function getKparLibraryPathOverrides(): Record<string, string> {
  return getSetting<Record<string, string>>("kparLibraryPaths") ?? {};
}

export function getDomainLibrariesConfig(): DomainLibrariesConfig {
  const domain = kparLibraryDefaults("domain");
  if (!domain) {
    throw new Error('Missing "domain" entry in kparLibrariesDefaults');
  }
  return {
    version: domain.version,
    format: domain.format,
    contentPath: domain.contentPath,
  };
}

export function isDefaultServerPath(value: string): boolean {
  return value === "sysmvp" || value === "spec42" || value === "sysml-language-server";
}

export function isSysmlDoc(doc: vscode.TextDocument | undefined): boolean {
  if (!doc) return false;
  return doc.languageId === "sysml" || doc.languageId === "kerml";
}

export function activeSysmlDocument(
  doc?: vscode.TextDocument
): vscode.TextDocument | undefined {
  if (doc && isSysmlDoc(doc)) {
    return doc;
  }
  const active = vscode.window.activeTextEditor?.document;
  return isSysmlDoc(active) ? active : undefined;
}
