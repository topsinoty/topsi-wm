import type { Desk, WindowCommands, Windows } from "./types.ts";
import type { Link, Observed } from "../../core/src/index.ts";

export function remoteWindows(server: Link<WindowCommands>, desk: Observed<Desk>): Windows {
  const windows = () => desk.state().windows;

  return {
    list: (workspace) =>
      windows().filter((item) => workspace === undefined || item.workspace === workspace),
    get: (id) => windows().find((item) => item.id === id),
    byPid: (pid) => windows().find((item) => item.pid === pid),
    focused: () => desk.state().focused,
    workspace: () => desk.state().workspace,
    subscribe: desk.subscribe,
    open: async (program, parameters) => server.call("open", program, parameters),
    focus(id) {
      server.send("focus", id);
    },
    move(id, rect) {
      server.send("move", id, rect);
    },
    setState(id, state) {
      server.send("setState", id, state);
    },
    close(id) {
      server.send("close", id);
    },
    switchWorkspace(workspace) {
      server.send("switchWorkspace", workspace);
    },
    focusToward(direction) {
      server.send("focusToward", direction);
    },
    configure(gap) {
      server.send("configure", gap);
    },
    resize(area) {
      server.send("resize", area);
    },
  };
}
