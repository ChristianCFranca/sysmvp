import * as assert from "assert";
import { documentationUrl } from "../../help/documentation";

describe("versioned documentation links", () => {
  it("keeps installed releases on their exact version, including older release lines", () => {
    assert.strictEqual(documentationUrl("0.60.2", "gettingStarted", false), "https://github.com/ChristianCFranca/sysmvp/blob/v0.60.2/docs/user/GETTING-STARTED.md");
    assert.strictEqual(documentationUrl("1.0.3", "troubleshooting", false), "https://github.com/ChristianCFranca/sysmvp/blob/v1.0.3/docs/user/TROUBLESHOOTING.md");
    assert.strictEqual(documentationUrl("1.0.3+build.1", "included", false), "https://github.com/ChristianCFranca/sysmvp/blob/v1.0.3/docs/reference/WHATS-INCLUDED.md");
  });

  it("uses explicitly unreleased documentation for development and prerelease builds", () => {
    assert.strictEqual(documentationUrl("0.60.2", "overview", true), "https://github.com/ChristianCFranca/sysmvp/blob/main/docs/README.md");
    assert.strictEqual(documentationUrl("1.1.0-rc.1", "domainLibraries", false), "https://github.com/ChristianCFranca/sysmvp/blob/main/docs/reference/DOMAIN-LIBRARIES.md");
  });

  it("rejects invalid version input rather than silently opening a different version", () => {
    assert.throws(() => documentationUrl("latest", "overview", false), /Invalid extension version/);
  });
});
