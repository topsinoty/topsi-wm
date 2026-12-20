export type WindowState = "normal" | "maximized" | "minimized";
export type Direction = "left" | "right" | "up" | "down";
export type Cancel = () => void;

export interface Rect {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}
export interface WindowInfo {
  readonly id: number;
  readonly pid: number;
  readonly title: string;
  readonly workspace: number;
  readonly rect: Rect;
  readonly state: WindowState;
  readonly z: number;
}
export interface WindowSpec {
  readonly pid: number;
  readonly title: string;
  readonly workspace?: number;
  readonly rect?: Partial<Rect>;
}
export interface Area {
  readonly width: number;
  readonly height: number;
}
export interface ManagerOptions {
  readonly gap?: number;
  readonly workspaces?: number;
  area(): Area;
  stop(pid: number): void;
}
export interface WindowManager {
  create(spec: WindowSpec): number;
  focus(id: number): void;
  move(id: number, rect: Partial<Rect>): void;
  setState(id: number, state: WindowState): void;
  setTitle(id: number, title: string): void;
  close(id: number): void;
  remove(id: number): void;
  list(workspace?: number): ReadonlyArray<WindowInfo>;
  get(id: number): WindowInfo | undefined;
  byPid(pid: number): WindowInfo | undefined;
  focused(): number | undefined;
  workspace(): number;
  switchWorkspace(workspace: number): void;
  focusToward(direction: Direction): void;
  configure(gap: number): void;
  subscribe(listener: () => void): Cancel;
}

interface Model {
  readonly windows: Map<number, WindowInfo>;
  readonly listeners: Set<() => void>;
  readonly options: ManagerOptions;
  gap: number;
  next: number;
  top: number;
  active: number;
  focusedId?: number;
}

const minimum = {
  w: 280,
  h: 160,
};

function emit(model: Model) {
  for (const listener of model.listeners) {
    listener();
  }
}

function checkWorkspace(model: Model, workspace: number) {
  const count = model.options.workspaces ?? 2;

  if (!Number.isSafeInteger(workspace) || workspace < 1 || workspace > count) {
    throw new Error("INVALID_WORKSPACE");
  }
}

function require(model: Model, id: number): WindowInfo {
  const window = model.windows.get(id);

  if (!window) {
    throw new Error("WINDOW_NOT_FOUND");
  }

  return window;
}

export function clampRect(rect: Rect, area: Area): Rect {
  const w = Math.min(Math.max(rect.w, minimum.w), Math.max(area.width, minimum.w));
  const h = Math.min(Math.max(rect.h, minimum.h), Math.max(area.height, minimum.h));

  return {
    w,
    h,
    x: Math.min(Math.max(rect.x, 0), Math.max(area.width - w, 0)),
    y: Math.min(Math.max(rect.y, 0), Math.max(area.height - h, 0)),
  };
}

function placement(model: Model, workspace: number, wanted: Partial<Rect> = {}): Rect {
  const area = model.options.area();
  const { gap } = model;

  const last = model.windows
    .values()
    .toArray()
    .findLast((item) => item.workspace === workspace);

  const base = last
    ? {
        x: last.rect.x + gap * 3,
        y: last.rect.y + gap * 3,
        w: last.rect.w,
        h: last.rect.h,
      }
    : {
        x: gap,
        y: gap,
        w: Math.min(720, area.width - gap * 2),
        h: Math.min(440, area.height - gap * 2),
      };

  const rect = clampRect(
    {
      ...base,
      ...wanted,
    },
    area,
  );

  return rect.x === last?.rect.x && rect.y === last.rect.y
    ? clampRect(
        {
          ...rect,
          x: gap,
          y: gap,
        },
        area,
      )
    : rect;
}

function update(model: Model, id: number, change: Partial<WindowInfo>) {
  model.windows.set(id, {
    ...require(model, id),
    ...change,
  });

  emit(model);
}

function visible(model: Model) {
  return model.windows
    .values()
    .filter((item) => item.workspace === model.active && item.state !== "minimized")
    .toArray();
}

function setFocus(model: Model, id: number | undefined) {
  if (id === undefined) {
    delete model.focusedId;
  } else {
    model.focusedId = id;
  }
}

function refocus(model: Model) {
  const candidates = visible(model).toSorted((left, right) => right.z - left.z);

  setFocus(model, candidates[0]?.id);
}

function raise(model: Model, id: number) {
  model.top += 1;
  model.focusedId = id;
  update(model, id, { z: model.top });
}

function center(rect: Rect) {
  return {
    x: rect.x + rect.w / 2,
    y: rect.y + rect.h / 2,
  };
}

function distanceToward(direction: Direction, from: Rect, to: Rect): number | undefined {
  const start = center(from);
  const end = center(to);
  const dx = end.x - start.x;
  const dy = end.y - start.y;

  const ahead = new Map<Direction, number>([
    ["left", -dx],
    ["right", dx],
    ["up", -dy],
    ["down", dy],
  ]).get(direction);

  return ahead !== undefined && ahead > 0 ? Math.hypot(dx, dy) : undefined;
}

function nearest(model: Model, direction: Direction) {
  const current = model.windows.get(model.focusedId ?? 0);

  if (!current) {
    return visible(model).at(0)?.id;
  }

  let best: { id: number; distance: number } | undefined;

  for (const item of visible(model)) {
    const distance = distanceToward(direction, current.rect, item.rect);

    if (distance !== undefined && distance < (best?.distance ?? Infinity)) {
      best = {
        distance,
        id: item.id,
      };
    }
  }

  return best?.id;
}

export function createWindowManager(options: ManagerOptions): WindowManager {
  const model: Model = {
    options,
    windows: new Map(),
    listeners: new Set(),
    gap: options.gap ?? 12,
    next: 1,
    top: 0,
    active: 1,
  };

  return {
    create(spec) {
      const workspace = spec.workspace ?? model.active;

      checkWorkspace(model, workspace);
      const id = model.next;

      model.next += 1;

      model.windows.set(id, {
        id,
        workspace,
        pid: spec.pid,
        title: spec.title,
        rect: placement(model, workspace, spec.rect),
        state: "normal",
        z: 0,
      });

      if (workspace !== model.active) {
        model.active = workspace;
      }

      raise(model, id);

      return id;
    },
    focus(id) {
      const window = require(model, id);

      model.active = window.workspace;

      if (window.state === "minimized") {
        model.windows.set(id, {
          ...window,
          state: "normal",
        });
      }

      raise(model, id);
    },
    move(id, rect) {
      const window = require(model, id);

      update(model, id, {
        rect: clampRect(
          {
            ...window.rect,
            ...rect,
          },
          options.area(),
        ),
        state: window.state === "maximized" ? "normal" : window.state,
      });
    },
    setState(id, state) {
      update(model, id, { state });

      if (!(state === "minimized" && model.focusedId === id)) {
        return;
      }

      refocus(model);
      emit(model);
    },
    setTitle(id, title) {
      update(model, id, { title });
    },
    close(id) {
      options.stop(require(model, id).pid);
    },
    remove(id) {
      if (!model.windows.delete(id)) {
        return;
      }

      if (model.focusedId === id) {
        refocus(model);
      }

      emit(model);
    },
    list(workspace) {
      return model.windows
        .values()
        .filter((item) => workspace === undefined || item.workspace === workspace)
        .toArray();
    },
    get: (id) => model.windows.get(id),
    byPid: (pid) => model.windows.values().find((item) => item.pid === pid),
    focused: () => model.focusedId,
    workspace: () => model.active,
    switchWorkspace(workspace) {
      checkWorkspace(model, workspace);
      model.active = workspace;
      refocus(model);
      emit(model);
    },
    focusToward(direction) {
      const id = nearest(model, direction);

      if (id !== undefined) {
        raise(model, id);
      }
    },
    configure(gap) {
      model.gap = gap;
      emit(model);
    },
    subscribe(listener) {
      model.listeners.add(listener);

      return () => {
        model.listeners.delete(listener);
      };
    },
  };
}
