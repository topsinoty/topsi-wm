import assert from "node:assert/strict";
import { test } from "node:test";
import { createWindowManager } from "../src/index.ts";

function fixture() {
  const stopped: Array<number> = [];

  const wm = createWindowManager({
    gap: 10,
    area: () => ({
      width: 1000,
      height: 600,
    }),
    stop(pid) {
      stopped.push(pid);
    },
  });

  return {
    wm,
    stopped,
  };
}

void test("new windows open beside the last one and take focus", () => {
  const { wm } = fixture();

  const first = wm.create({
    pid: 2,
    title: "Terminal",
  });

  const second = wm.create({
    pid: 3,
    title: "Editor",
  });

  const a = wm.get(first)?.rect;
  const b = wm.get(second)?.rect;

  assert.deepEqual(a, {
    x: 10,
    y: 10,
    w: 720,
    h: 440,
  });

  assert.equal(b?.x, 40);
  assert.equal(b.y, 40);
  assert.equal(wm.focused(), second);
  assert.equal(wm.byPid(2)?.id, first);
});

void test("windows stay inside the area and keep a minimum size", () => {
  const { wm } = fixture();

  const id = wm.create({
    pid: 2,
    title: "Terminal",
  });

  wm.move(id, {
    x: 5000,
    y: -50,
    w: 10,
    h: 10,
  });

  assert.deepEqual(wm.get(id)?.rect, {
    x: 720,
    y: 0,
    w: 280,
    h: 160,
  });
});

void test("closing asks the kernel to stop the process and removal refocuses", () => {
  const { wm, stopped } = fixture();

  const first = wm.create({
    pid: 2,
    title: "One",
  });

  const second = wm.create({
    pid: 3,
    title: "Two",
  });

  wm.close(second);
  assert.deepEqual(stopped, [3]);
  assert.ok(wm.get(second));
  wm.remove(second);
  assert.equal(wm.get(second), undefined);
  assert.equal(wm.focused(), first);
});

void test("minimize, maximize and workspaces change what is visible and focused", () => {
  const { wm } = fixture();

  const editor = wm.create({
    pid: 4,
    title: "Editor",
    workspace: 2,
  });

  assert.equal(wm.workspace(), 2);
  wm.switchWorkspace(1);
  assert.equal(wm.focused(), undefined);
  wm.focus(editor);
  assert.equal(wm.workspace(), 2);
  wm.setState(editor, "maximized");
  assert.equal(wm.get(editor)?.state, "maximized");
  wm.setState(editor, "minimized");
  assert.equal(wm.focused(), undefined);
  wm.focus(editor);
  assert.equal(wm.get(editor)?.state, "normal");

  assert.throws(() => {
    wm.switchWorkspace(3);
  }, new Error("INVALID_WORKSPACE"));
});

void test("focus moves toward the nearest window in a direction", () => {
  const { wm } = fixture();

  const left = wm.create({
    pid: 2,
    title: "Left",
    rect: {
      x: 0,
      y: 0,
      w: 300,
      h: 200,
    },
  });

  const right = wm.create({
    pid: 3,
    title: "Right",
    rect: {
      x: 600,
      y: 0,
      w: 300,
      h: 200,
    },
  });

  wm.focusToward("left");
  assert.equal(wm.focused(), left);
  wm.focusToward("left");
  assert.equal(wm.focused(), left);
  wm.focusToward("right");
  assert.equal(wm.focused(), right);
});

void test("subscribers hear about changes until they cancel", () => {
  const { wm } = fixture();
  let count = 0;

  const stop = wm.subscribe(() => {
    count += 1;
  });

  const id = wm.create({
    pid: 2,
    title: "One",
  });

  wm.setTitle(id, "Renamed");
  stop();
  wm.remove(id);
  assert.equal(count, 2);
  assert.equal(wm.list().length, 0);
});
