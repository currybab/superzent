import assert from "node:assert/strict";
import { after, before, mock, test } from "node:test";

import worker from "./src/worker.js";

const githubApi = "https://api.github.com/repos/currybab/superzent";
const downloads = "https://github.com/currybab/superzent/releases/download";
const supportedTargets = [
  ["macos", "aarch64", "superzent-remote-server-macos-aarch64.gz"],
  ["linux", "aarch64", "superzent-remote-server-linux-aarch64.gz"],
  ["linux", "x86_64", "superzent-remote-server-linux-x86_64.gz"],
];
const unsupportedTargets = [
  ["macos", "x86_64", "superzent-remote-server-macos-x86_64.gz"],
  ["windows", "x86_64", "superzent-remote-server-windows-x86_64.gz"],
];

function release(tag, flags = {}) {
  return {
    tag_name: tag,
    draft: false,
    prerelease: false,
    ...flags,
    // Include unsupported assets so a 404 proves the Worker rejects the platform.
    assets: [...supportedTargets, ...unsupportedTargets].map(([, , name]) => ({
      name,
      browser_download_url: `${downloads}/${tag}/${name}`,
    })),
  };
}

function requestAsset(version, os, arch, action = "asset") {
  const query = new URLSearchParams({
    asset: "superzent-remote-server",
    os,
    arch,
  });
  return worker.fetch(
    new Request(`https://releases.example/releases/stable/${version}/${action}?${query}`),
    {},
  );
}

before(() => {
  const responses = new Map([
    [
      `${githubApi}/releases?per_page=20`,
      [
        release("v0.8.3", { draft: true }),
        release("v0.8.2-pre", { prerelease: true }),
        release("v0.8.1"),
        release("v0.8.0"),
      ],
    ],
    [`${githubApi}/releases/tags/v0.8.0`, release("v0.8.0")],
  ]);

  mock.method(globalThis, "fetch", async (url) => {
    assert.ok(responses.has(url), `Unexpected request: ${url}`);
    return Response.json(responses.get(url));
  });
});

after(() => mock.restoreAll());

for (const [version, resolvedVersion] of [
  ["latest", "0.8.1"],
  ["0.8.0", "0.8.0"],
]) {
  for (const [os, arch, name] of supportedTargets) {
    test(`${version} resolves the ${os} ${arch} remote server`, async () => {
      const response = await requestAsset(version, os, arch);

      assert.equal(response.status, 200);
      assert.deepEqual(await response.json(), {
        version: resolvedVersion,
        url: `${downloads}/v${resolvedVersion}/${name}`,
      });
    });
  }
}

for (const [os, arch] of unsupportedTargets) {
  test(`rejects the unsupported ${os} ${arch} remote server`, async () => {
    const response = await requestAsset("latest", os, arch);

    assert.equal(response.status, 404);
    assert.deepEqual(await response.json(), { error: "Asset not found" });
  });
}

test("download redirects to the macos aarch64 remote server", async () => {
  const response = await requestAsset("0.8.0", "macos", "aarch64", "download");

  assert.equal(response.status, 302);
  assert.equal(
    response.headers.get("location"),
    `${downloads}/v0.8.0/superzent-remote-server-macos-aarch64.gz`,
  );
});
