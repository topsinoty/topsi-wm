import type { Rect, WindowInfo, WindowManager } from "./model.ts";

export type WindowDisplay = Pick<WindowManager, "get" | "list" | "workspace"> &
  Pick<WindowManager, "focused" | "subscribe" | "focus"> &
  Pick<WindowManager, "move" | "setState" | "close">;

export interface WindowsView {
  content(id: number): HTMLElement | undefined;
  dispose(): void;
}

interface Frame {
  readonly root: HTMLElement;
  readonly heading: HTMLElement;
  readonly body: HTMLElement;
  readonly maximize: HTMLButtonElement;
}

interface Drag {
  readonly id: number;
  readonly mode: "move" | "resize";
  readonly startX: number;
  readonly startY: number;
  readonly rect: Rect;
}

const step = 16;
const ariaLabel = "aria-label";

function button(label: string, text: string, action: () => void) {
  const element = document.createElement("button");

  element.type = "button";
  element.textContent = text;
  element.setAttribute(ariaLabel, label);
  element.addEventListener("click", action);

  return element;
}

function keyMove(event: KeyboardEvent, rect: Rect): Partial<Rect> | undefined {
  const moves = new Map([
    ["ArrowLeft", [-step, 0]],
    ["ArrowRight", [step, 0]],
    ["ArrowUp", [0, -step]],
    ["ArrowDown", [0, step]],
  ]);

  const [dx = 0, dy = 0] = moves.get(event.key) ?? [];

  if (dx === 0 && dy === 0) {
    return undefined;
  }

  return event.shiftKey
    ? {
        w: rect.w + dx,
        h: rect.h + dy,
      }
    : {
        x: rect.x + dx,
        y: rect.y + dy,
      };
}

function dragged(drag: Drag, event: PointerEvent): Partial<Rect> {
  const dx = event.clientX - drag.startX;
  const dy = event.clientY - drag.startY;

  return drag.mode === "move"
    ? {
        x: drag.rect.x + dx,
        y: drag.rect.y + dy,
      }
    : {
        w: drag.rect.w + dx,
        h: drag.rect.h + dy,
      };
}

function paint(
  frame: Frame,
  window: WindowInfo,
  state: { active: number; focused: number | undefined },
) {
  const { root, heading, maximize } = frame;
  const { rect } = window;
  const isMaximized = window.state === "maximized";

  root.hidden = window.workspace !== state.active || window.state === "minimized";
  root.classList.toggle("focused", window.id === state.focused);
  root.classList.toggle("maximized", isMaximized);
  root.style.zIndex = String(window.z + 10);
  root.style.inset = isMaximized ? "0" : "";
  root.style.left = isMaximized ? "" : `${String(rect.x)}px`;
  root.style.top = isMaximized ? "" : `${String(rect.y)}px`;
  root.style.width = isMaximized ? "" : `${String(rect.w)}px`;
  root.style.height = isMaximized ? "" : `${String(rect.h)}px`;
  root.setAttribute(ariaLabel, window.title);
  heading.textContent = window.title;

  maximize.setAttribute(
    "aria-label",
    isMaximized ? `Restore ${window.title}` : `Maximize ${window.title}`,
  );

  maximize.textContent = isMaximized ? "❐" : "□";
}

export function mountWindows(layer: HTMLElement, wm: WindowDisplay): WindowsView {
  const frames = new Map<number, Frame>();
  const pointer: { drag?: Drag } = {};

  function begin(id: number, mode: Drag["mode"], event: PointerEvent) {
    const window = wm.get(id);
    const target = event.currentTarget;

    if (!window || !(target instanceof HTMLElement) || event.button !== 0) {
      return;
    }

    event.preventDefault();
    target.setPointerCapture(event.pointerId);

    pointer.drag = {
      id,
      mode,
      startX: event.clientX,
      startY: event.clientY,
      rect: window.rect,
    };
  }

  function moving(event: PointerEvent) {
    if (pointer.drag) {
      wm.move(pointer.drag.id, dragged(pointer.drag, event));
    }
  }

  function finish() {
    delete pointer.drag;
  }

  function track(element: HTMLElement) {
    element.addEventListener("pointermove", moving);
    element.addEventListener("pointerup", finish);
    element.addEventListener("pointercancel", finish);
  }

  function toggle(id: number) {
    wm.setState(id, wm.get(id)?.state === "maximized" ? "normal" : "maximized");
  }

  function create(window: WindowInfo): Frame {
    const { id } = window;
    const root = document.createElement("section");
    const bar = document.createElement("header");
    const heading = document.createElement("h2");
    const body = document.createElement("div");
    const corner = document.createElement("div");
    const controls = document.createElement("div");

    const maximize = button("Maximize", "□", () => {
      toggle(id);
    });

    root.className = "window";
    bar.className = "window-bar";
    heading.tabIndex = 0;
    heading.title = "Drag to move. Arrow keys move, Shift and arrows resize.";
    body.className = "window-body";
    corner.className = "window-resize";
    corner.setAttribute("aria-hidden", "true");
    controls.className = "window-controls";

    controls.append(
      button(`Minimize ${window.title}`, "–", () => {
        wm.setState(id, "minimized");
      }),
      maximize,
      button(`Close ${window.title}`, "×", () => {
        wm.close(id);
      }),
    );

    bar.append(heading, controls);
    root.append(bar, body, corner);

    root.addEventListener(
      "pointerdown",
      (event) => {
        if (wm.focused() !== id) {
          wm.focus(id);
        }

        if (event.altKey) {
          begin(id, "move", event);
        }
      },
      { capture: true },
    );

    heading.addEventListener("pointerdown", (event) => {
      begin(id, "move", event);
    });

    heading.addEventListener("dblclick", () => {
      toggle(id);
    });

    heading.addEventListener("keydown", (event) => {
      const current = wm.get(id);
      const change = current && keyMove(event, current.rect);

      if (!change) {
        return;
      }

      event.preventDefault();
      wm.move(id, change);
    });

    corner.addEventListener("pointerdown", (event) => {
      begin(id, "resize", event);
    });

    for (const element of [root, heading, corner]) {
      track(element);
    }

    layer.append(root);

    return {
      root,
      heading,
      body,
      maximize,
    };
  }

  function render() {
    const windows = wm.list();
    const ids = new Set(windows.map((item) => item.id));

    const gone = frames
      .keys()
      .filter((id) => !ids.has(id))
      .toArray();

    for (const id of gone) {
      frames.get(id)?.root.remove();
      frames.delete(id);
    }

    const state = {
      active: wm.workspace(),
      focused: wm.focused(),
    };

    for (const window of windows) {
      const frame = frames.get(window.id) ?? create(window);

      frames.set(window.id, frame);
      paint(frame, window, state);
    }
  }

  const stop = wm.subscribe(render);

  render();

  return {
    content: (id) => frames.get(id)?.body,
    dispose() {
      stop();

      for (const frame of frames.values()) {
        frame.root.remove();
      }

      frames.clear();
    },
  };
}
