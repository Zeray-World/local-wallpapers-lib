import test from "node:test";
import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

import {
  WallpaperError,
  WorkshopTimeoutError,
  openWorkshopItem,
  waitForWorkshopItem,
  workshopUrl,
} from "../dist/esm/index.js";

const here = path.dirname(fileURLToPath(import.meta.url));
const FIXTURES = path.resolve(here, "../../../shared/fixtures");

function fixtureOptions() {
  return { workshopDirs: [path.join(FIXTURES, "root", "workshop", "431960")] };
}

function tempDir() {
  return fs.mkdtempSync(path.join(os.tmpdir(), "local-wallpapers-js-"));
}

test("workshopUrl validation", () => {
  assert.equal(workshopUrl("1970533228"), "steam://url/CommunityFilePage/1970533228");
  for (const bad of ["", "abc", "123abc", "../123", "12 3", 1970533228]) {
    assert.throws(() => workshopUrl(bad), WallpaperError);
    assert.throws(() => openWorkshopItem(bad), WallpaperError);
  }
});

test("waitForWorkshopItem finds an existing item", async () => {
  const result = await waitForWorkshopItem("1970533228", {
    timeoutSeconds: 0,
    intervalSeconds: 0.05,
    options: fixtureOptions(),
  });
  assert.equal(result, path.join(FIXTURES, "root", "workshop", "431960", "1970533228"));
});

test("waitForWorkshopItem times out", async () => {
  const started = Date.now();
  await assert.rejects(
    waitForWorkshopItem("9999999999", {
      timeoutSeconds: 0.2,
      intervalSeconds: 0.05,
      options: fixtureOptions(),
    }),
    WorkshopTimeoutError,
  );
  assert.equal(Date.now() - started < 5000, true);
});

test("waitForWorkshopItem returns when the item appears later", async () => {
  const workshop = path.join(tempDir(), "431960");
  fs.mkdirSync(workshop, { recursive: true });
  setTimeout(() => {
    const item = path.join(workshop, "555000111");
    fs.mkdirSync(item, { recursive: true });
    fs.writeFileSync(path.join(item, "project.json"), '{"title": "later"}');
  }, 150);

  const result = await waitForWorkshopItem("555000111", {
    timeoutSeconds: 5,
    intervalSeconds: 0.05,
    options: { workshopDirs: [workshop] },
  });
  assert.equal(result, path.join(workshop, "555000111"));
});

test("waitForWorkshopItem rejects invalid timeout", async () => {
  for (const bad of [Number.NaN, "300"]) {
    await assert.rejects(
      waitForWorkshopItem("1970533228", { timeoutSeconds: bad, options: fixtureOptions() }),
      WallpaperError,
    );
  }
});

test("waitForWorkshopItem without workshop directory raises", async () => {
  await assert.rejects(
    waitForWorkshopItem("1970533228", {
      timeoutSeconds: 0.1,
      options: { workshopDirs: [path.join(tempDir(), "missing")] },
    }),
    WallpaperError,
  );
});
