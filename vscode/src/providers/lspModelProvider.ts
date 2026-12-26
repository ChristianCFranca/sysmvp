import * as vscode from "vscode";
import { LSPErrorCodes, ResponseError, type LanguageClient } from "vscode-languageclient/node";
import { log } from "../logger";

export interface PositionDTO { line: number; character: number }
export type { SysmlServerStatsDto as SysMLServerStats } from "../generated/editor-status";
import type { SysmlServerStatsDto as SysMLServerStats } from "../generated/editor-status";
export interface SysMLClearCacheResult {
  documents: number;
  symbolTables: number;
  semanticTokens: number;
}
export interface LibrarySearchItem {
  name: string; kind: string; container?: string; uri: string;
  range: { start: PositionDTO; end: PositionDTO }; score: number;
  source: "standard" | "domain" | "custom"; path?: string;
}
export interface LibrarySearchPackage { name: string; path: string; source: "standard" | "domain" | "custom"; symbols: LibrarySearchItem[] }
export interface LibrarySearchSource { source: "standard" | "domain" | "custom"; packages: LibrarySearchPackage[] }
export interface SysMLLibrarySearchResult { sources: LibrarySearchSource[]; symbolTotal: number; total: number }
export interface SysMLKparLibraryStatus { id: string; displayName: string; pinnedVersion: string; installedVersion?: string; format: string; available: boolean; resolvedPath?: string; sourceKind: string; versionMatches: boolean; isInstalled: boolean; statusMessage?: string }
export interface SysMLStdlibLibraryStatus { pinnedVersion: string; installedVersion?: string; format: string; available: boolean; resolvedPath?: string; sourceKind: string; versionMatches: boolean; statusMessage?: string }
export interface SysMLLibraryStatusResult { stdlib: SysMLStdlibLibraryStatus; kparLibraries: SysMLKparLibraryStatus[] }

export function hasWorkspaceFolder(): boolean { return (vscode.workspace.workspaceFolders?.length ?? 0) > 0; }
export function isPendingAnalysisError(error: unknown): boolean {
  return error instanceof ResponseError && error.code === LSPErrorCodes.ContentModified;
}
export function isClientNotRunningError(error: unknown): boolean {
  return error instanceof Error && /Client is not running/i.test(error.message);
}

/** Thin adapter for the custom RPCs still consumed by the extension. */
export class LspModelProvider {
  constructor(private readonly client: LanguageClient) {}
  async getServerStats(): Promise<SysMLServerStats | undefined> {
    try { return await this.client.sendRequest<SysMLServerStats>("sysml/serverStats"); }
    catch (error) { log("getServerStats failed", error); return undefined; }
  }
  async clearCache(): Promise<SysMLClearCacheResult | undefined> {
    try { return await this.client.sendRequest<SysMLClearCacheResult>("sysml/clearCache"); }
    catch (error) { log("clearCache failed", error); return undefined; }
  }
  async searchLibraries(query: string, limit = 100): Promise<SysMLLibrarySearchResult> {
    return await this.client.sendRequest<SysMLLibrarySearchResult>("sysml/librarySearch", { query, limit });
  }
  async getLibraryStatus(): Promise<SysMLLibraryStatusResult> {
    return await this.client.sendRequest<SysMLLibraryStatusResult>("sysml/libraryStatus", {});
  }
}
