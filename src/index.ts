export interface WindowSpec {
  readonly title: string;
  readonly workspace: number;
}

export interface Window extends WindowSpec {
  readonly id: number;
}

export interface WindowManager {
  open(spec: WindowSpec): number;
  close(id: number): void;
  focus(id: number): void;
  focused(): number | undefined;
  switchWorkspace(workspace: number): void;
  workspace(): number;
  windows(workspace?: number): ReadonlyArray<Window>;
}

const ensureWorkspace = (workspace: number): void => {
  if (!Number.isSafeInteger(workspace) || workspace < 1) {
    throw new Error("INVALID_WORKSPACE");
  }
};

export function createWindowManager(): WindowManager {
  let nextId = 1;
  let activeWorkspace = 1;
  let focusedId: number | undefined;
  const windows = new Map<number, Window>();

  return {
    open(spec) {
      ensureWorkspace(spec.workspace);
      const id = nextId;

      nextId += 1;

      windows.set(id, {
        id,
        title: spec.title,
        workspace: spec.workspace,
      });

      focusedId = id;

      return id;
    },
    close(id) {
      windows.delete(id);

      if (focusedId === id) {
        focusedId = windows.values().find((window) => window.workspace === activeWorkspace)?.id;
      }
    },
    focus(id) {
      const window = windows.get(id);

      if (!window) {
        throw new Error("WINDOW_NOT_FOUND");
      }

      if (window.workspace !== activeWorkspace) {
        throw new Error("WINDOW_NOT_VISIBLE");
      }

      focusedId = id;
    },
    focused: () => focusedId,
    switchWorkspace(workspace) {
      ensureWorkspace(workspace);
      activeWorkspace = workspace;
      const visible = windows.values().find((window) => window.workspace === workspace);

      focusedId = visible?.id;
    },
    workspace: () => activeWorkspace,
    windows(workspace = activeWorkspace) {
      ensureWorkspace(workspace);

      return windows
        .values()
        .filter((window) => window.workspace === workspace)
        .map((window) => ({ ...window }))
        .toArray();
    },
  };
}
