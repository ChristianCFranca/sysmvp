// The document URIs of a fixture, free of the machine that wrote it.

/** The same file URI with the drive letter in either case and its colon plain or encoded. */
function spellings(uri: string): string[] {
  const drive = /^file:\/\/\/([a-zA-Z])(?::|%3A)/i.exec(uri);
  if (!drive) return [uri];
  const rest = uri.slice(drive[0].length);
  return [drive[1].toLowerCase(), drive[1].toUpperCase()].flatMap((letter) => [":", "%3A", "%3a"].map((colon) => `file:///${letter}${colon}${rest}`));
}

/** The URIs in `text` that name a place on somebody's machine instead of a placeholder. */
export function machineUris(text: string): string[] {
  return (text.match(/file:\/\/[^"]*/g) ?? []).filter((uri) => !/^file:\/\/\/(spec42|stdlib)\//.test(uri));
}

/**
 * Rewrites the URIs of the repository and of the standard library to stable placeholders. On
 * Windows, Node writes the drive letter of a URI in upper case and the CLI in lower case. Throws
 * when an address of this machine is left: the fixtures are public.
 */
export function withStableUris(text: string, repositoryUri: string): string {
  let stable = text;
  for (const uri of spellings(repositoryUri)) stable = stable.replaceAll(`${uri}/`, "file:///spec42/");
  // The standard library is read from the user's data directory; keep only its file name.
  stable = stable.replace(/file:\/\/\/[^"]*\/standard-library\/versions\/([^/"]+)\/[^"]*\/([^/"]+\.(?:sysml|kerml))/g, "file:///stdlib/$1/$2");
  const left = machineUris(stable);
  if (left.length > 0) throw new Error(`The fixture would name a place on this machine: ${left[0]}`);
  return stable;
}
