// The fixtures are public: none may name a place on the machine that wrote it.
import { readdirSync, readFileSync } from "node:fs";
import path from "node:path";
import { describe, expect, it } from "vitest";
import { machineUris, withStableUris } from "../scripts/fixture-uris.ts";
import { FIXTURE_DIR } from "./support.ts";

describe("fixture URIs", () => {
  const stable = '"uri":"file:///sysmvp/a/M.sysml"';

  it("rewrites the repository, however each tool spells its address", () => {
    for (const [written, repository] of [
      ["file:///work/repo", "file:///work/repo"],
      ["file:///c:/some%20place/repo", "file:///C:/some%20place/repo"],
      ["file:///C:/some%20place/repo", "file:///c:/some%20place/repo"],
      ["file:///c%3A/some%20place/repo", "file:///C:/some%20place/repo"],
    ]) {
      expect(withStableUris(`"uri":"${written}/a/M.sysml"`, repository), written).toBe(stable);
    }
  });

  it("rewrites the standard library to its version and file name", () => {
    const library = '"uri":"file:///c:/data/standard-library/versions/2026-04/Kernel/ScalarValues.kerml"';
    expect(withStableUris(library, "file:///C:/repo")).toBe('"uri":"file:///stdlib/2026-04/ScalarValues.kerml"');
  });

  it("refuses to write any other address, such as a folder whose name starts like the repository's", () => {
    for (const uri of ["file:///elsewhere/M.sysml", "file:///work/repo-copy/M.sysml"]) {
      expect(() => withStableUris(`"uri":"${uri}"`, "file:///work/repo"), uri).toThrow(/this machine/);
    }
  });

  it("holds for every fixture", () => {
    const files = readdirSync(FIXTURE_DIR, { recursive: true, encoding: "utf8" }).filter((file) => file.endsWith(".json"));
    expect(files.length).toBeGreaterThan(0);
    for (const file of files) expect(machineUris(readFileSync(path.join(FIXTURE_DIR, file), "utf8")), file).toEqual([]);
  });
});
