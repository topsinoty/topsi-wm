export type WindowState = "normal" | "maximized" | "minimized";

export type Direction = "left" | "right" | "up" | "down";

export type Cancel = () => void;

export type Rect = Readonly<{
  x: number;
  y: number;
  w: number;
  h: number;
}>;

export type WindowInfo = Readonly<{
  id: number;
  pid: number;
  title: string;
  workspace: number;
  rect: Rect;
  state: WindowState;
  z: number;
}>;

export type WindowSpec = Readonly<{
  pid: number;
  title: string;
  workspace?: number;
  rect?: Partial<Rect>;
}>;

export type Area = Readonly<{
  width: number;
  height: number;
}>;

export type ManagerOptions = Readonly<{
  gap?: number;
  workspaces?: number;
  area(): Area;
  stop(pid: number): void;
}>;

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

export interface Model {
  readonly windows: Map<number, WindowInfo>;
  readonly listeners: Set<() => void>;
  readonly options: ManagerOptions;
  gap: number;
  next: number;
  top: number;
  active: number;
  focusedId?: number;
}

export type WindowDisplay = Pick<WindowManager, "get" | "list" | "workspace"> &
  Pick<WindowManager, "focused" | "subscribe" | "focus"> &
  Pick<WindowManager, "move" | "setState" | "close">;

export interface WindowsView {
  content(id: number): HTMLElement | undefined;
  dispose(): void;
}

export type Frame = Readonly<{
  root: HTMLElement;
  heading: HTMLElement;
  body: HTMLElement;
  maximize: HTMLButtonElement;
}>;

export type Drag = Readonly<{
  id: number;
  mode: "move" | "resize";
  startX: number;
  startY: number;
  rect: Rect;
}>;

export type Desk = Readonly<{
  windows: ReadonlyArray<WindowInfo>;
  workspace: number;
  focused?: number;
}>;

export type WindowCommands = Pick<
  WindowManager,
  "focus" | "move" | "setState" | "close" | "switchWorkspace" | "focusToward" | "configure"
> &
  Readonly<{
    open(program: string, parameters: ReadonlyArray<string>): Promise<number>;
    resize(area: Area): void;
  }>;

export type Windows = Omit<WindowManager, "create" | "remove" | "setTitle"> &
  Pick<WindowCommands, "open" | "resize">;
