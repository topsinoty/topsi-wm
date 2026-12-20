import assert from "node:assert/strict";
import { test } from "node:test";
import { createWindowManager } from "../src/index.ts";

void test("window manager owns workspaces, windows and focus", () => {
  const wm = createWindowManager();

  const first = wm.open({
    title: "Terminal",
    workspace: 1,
  });

  const second = wm.open({
    title: "Editor",
    workspace: 2,
  });

  assert.equal(wm.focused(), second);
  wm.switchWorkspace(1);
  assert.equal(wm.focused(), first);

  assert.deepEqual(
    wm.windows(1).map((window) => window.title),
    ["Terminal"],
  );

  wm.close(first);
  assert.equal(wm.focused(), undefined);
});

void test("window manager refuses invalid workspace numbers", () => {
  const wm = createWindowManager();

  assert.throws(
    () => {
      wm.switchWorkspace(0);
    },
    { message: "INVALID_WORKSPACE" },
  );
});
