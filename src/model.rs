use crate::action::{Action, event_key};
use crate::settings::{self, WM, WM_DEFAULTS};
use crate::{
    Area, Config, Desk, Direction, Effect, Grabs, Message, Placement, Rect, Settings, Source,
    WindowInfo, WindowState,
};
use serde::{Deserialize, Serialize};
use topsi_core::Package;
use tsify::Tsify;

const MINIMUM: Area = Area {
    width: 280.0,
    height: 160.0,
};

#[derive(Clone, Serialize, Deserialize, Tsify)]
pub struct Manager {
    windows: Vec<WindowInfo>,
    home: String,
    settings: Settings,
    next: u32,
    top: u32,
    active: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    focused: Option<u32>,
    area: Area,
}

pub fn clamp(rect: Rect, area: Area) -> Rect {
    let w = rect.w.max(MINIMUM.width).min(area.width.max(MINIMUM.width));
    let h = rect
        .h
        .max(MINIMUM.height)
        .min(area.height.max(MINIMUM.height));
    Rect {
        w,
        h,
        x: rect.x.max(0.0).min((area.width - w).max(0.0)),
        y: rect.y.max(0.0).min((area.height - h).max(0.0)),
    }
}

fn merge(rect: Rect, change: Placement) -> Rect {
    Rect {
        x: change.x.unwrap_or(rect.x),
        y: change.y.unwrap_or(rect.y),
        w: change.w.unwrap_or(rect.w),
        h: change.h.unwrap_or(rect.h),
    }
}

fn center(rect: Rect) -> (f64, f64) {
    (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
}

fn distance(direction: Direction, from: Rect, to: Rect) -> Option<f64> {
    let (start, end) = (center(from), center(to));
    let (dx, dy) = (end.0 - start.0, end.1 - start.1);
    let ahead = match direction {
        Direction::Left => -dx,
        Direction::Right => dx,
        Direction::Up => -dy,
        Direction::Down => dy,
    };
    (ahead > 0.0).then(|| dx.hypot(dy))
}

impl Manager {
    fn window(&mut self, id: u32) -> Result<&mut WindowInfo, String> {
        self.windows
            .iter_mut()
            .find(|item| item.id == id)
            .ok_or_else(|| "WINDOW_NOT_FOUND".to_owned())
    }

    fn check(&self, workspace: u32) -> Result<(), String> {
        if (1..=self.settings.workspaces).contains(&workspace) {
            Ok(())
        } else {
            Err("INVALID_WORKSPACE".to_owned())
        }
    }

    fn placement(&self, workspace: u32, wanted: Placement) -> Rect {
        let gap = f64::from(self.settings.gap);
        let last = self
            .windows
            .iter()
            .rev()
            .find(|item| item.workspace == workspace);
        let base = last.map_or(
            Rect {
                x: gap,
                y: gap,
                w: 720f64.min(self.area.width - gap * 2.0),
                h: 440f64.min(self.area.height - gap * 2.0),
            },
            |item| Rect {
                x: item.rect.x + gap * 3.0,
                y: item.rect.y + gap * 3.0,
                ..item.rect
            },
        );
        let rect = clamp(merge(base, wanted), self.area);
        match last {
            Some(item) if item.rect.x == rect.x && item.rect.y == rect.y => clamp(
                Rect {
                    x: gap,
                    y: gap,
                    ..rect
                },
                self.area,
            ),
            _ => rect,
        }
    }

    fn visible(&self) -> impl Iterator<Item = &WindowInfo> {
        self.windows
            .iter()
            .filter(|item| item.workspace == self.active && item.state != WindowState::Minimized)
    }

    fn refocus(&mut self) {
        self.focused = self.visible().max_by_key(|item| item.z).map(|item| item.id);
    }

    fn raise(&mut self, id: u32) -> Result<(), String> {
        self.top += 1;
        let top = self.top;
        self.window(id)?.z = top;
        self.focused = Some(id);
        Ok(())
    }

    fn nearest(&self, direction: Direction) -> Option<u32> {
        let Some(current) = self
            .windows
            .iter()
            .find(|item| Some(item.id) == self.focused)
        else {
            return self.visible().next().map(|item| item.id);
        };
        self.visible()
            .filter_map(|item| Some((distance(direction, current.rect, item.rect)?, item.id)))
            .min_by(|left, right| left.0.total_cmp(&right.0))
            .map(|(_, id)| id)
    }

    fn desk(&self) -> Effect {
        let settings = &self.settings;
        Effect::Render(Desk {
            windows: self.windows.clone(),
            workspace: self.active,
            workspaces: settings.workspaces,
            page: settings.page,
            min_width: settings.min_width,
            grabs: Grabs {
                modifier: settings.keys.modifier,
                keys: settings
                    .bind
                    .iter()
                    .filter(|(_, action)| action.as_str() != "none")
                    .map(|(key, _)| event_key(key))
                    .collect(),
            },
            focused: self.focused,
        })
    }

    fn paths(&self) -> Vec<String> {
        vec![
            "/etc/wm.toml".into(),
            format!("{}/.config/wm.toml", self.home),
        ]
    }

    fn configure(&mut self, sources: &[Source]) -> Vec<Effect> {
        let layers: Vec<settings::Source> = sources
            .iter()
            .map(|source| settings::Source {
                path: source.path.clone(),
                text: source.text.clone(),
            })
            .collect();
        let (next, problem) = settings::load(&layers, &WM, WM_DEFAULTS, self.settings.clone());
        self.settings = next;
        self.active = self.active.min(self.settings.workspaces);
        vec![
            Effect::Problems {
                problems: problem.into_iter().collect(),
            },
            self.desk(),
        ]
    }

    fn key(&mut self, key: &str) -> Result<Vec<Effect>, String> {
        let bound = self
            .settings
            .bind
            .iter()
            .find(|(name, _)| event_key(name) == key)
            .map(|(_, action)| Action::parse(action));
        let Some(action) = bound.transpose()? else {
            return Ok(Vec::new());
        };
        match action {
            Action::Focus(direction) => self.apply(Message::FocusToward { direction }),
            Action::Workspace(workspace) => self.apply(Message::SwitchWorkspace { workspace }),
            Action::Close => match self.focused {
                Some(id) => self.apply(Message::Close { id }),
                None => Ok(Vec::new()),
            },
            Action::Exec(mut words) => {
                let program = words.remove(0);
                Ok(vec![Effect::Exec {
                    program,
                    args: words,
                }])
            }
            Action::Open(mut words) => {
                let program = words.remove(0);
                Ok(vec![Effect::Open {
                    program,
                    args: words,
                }])
            }
            Action::None => Ok(Vec::new()),
        }
    }

    fn create(
        &mut self,
        pid: u32,
        title: String,
        workspace: Option<u32>,
        rect: Option<Placement>,
    ) -> Result<u32, String> {
        let workspace = workspace.unwrap_or(self.active);
        self.check(workspace)?;
        let id = self.next;
        self.next += 1;
        let rect = self.placement(workspace, rect.unwrap_or_default());
        self.windows.push(WindowInfo {
            id,
            pid,
            title,
            workspace,
            rect,
            state: WindowState::Normal,
            z: 0,
        });
        self.active = workspace;
        self.raise(id)?;
        Ok(id)
    }

    fn apply(&mut self, message: Message) -> Result<Vec<Effect>, String> {
        match message {
            Message::Create {
                pid,
                title,
                workspace,
                rect,
            } => {
                let id = self.create(pid, title, workspace, rect)?;
                return Ok(vec![Effect::Opened { id }, self.desk()]);
            }
            Message::Focus { id } => {
                let window = self.window(id)?;
                if window.state == WindowState::Minimized {
                    window.state = WindowState::Normal;
                }
                self.active = window.workspace;
                self.raise(id)?;
            }
            Message::Move { id, rect } => {
                let area = self.area;
                let window = self.window(id)?;
                window.rect = clamp(merge(window.rect, rect), area);
                if window.state == WindowState::Maximized {
                    window.state = WindowState::Normal;
                }
            }
            Message::SetState { id, state } => {
                self.window(id)?.state = state;
                if state == WindowState::Minimized && self.focused == Some(id) {
                    self.refocus();
                }
            }
            Message::SetTitle { id, title } => self.window(id)?.title = title,
            Message::Close { id } => {
                let pid = self.window(id)?.pid;
                return Ok(vec![Effect::Stop { pid }]);
            }
            Message::Remove { id } => {
                let count = self.windows.len();
                self.windows.retain(|item| item.id != id);
                if self.windows.len() == count {
                    return Ok(Vec::new());
                }
                if self.focused == Some(id) {
                    self.refocus();
                }
            }
            Message::SwitchWorkspace { workspace } => {
                self.check(workspace)?;
                self.active = workspace;
                self.refocus();
            }
            Message::FocusToward { direction } => match self.nearest(direction) {
                Some(id) => self.raise(id)?,
                None => return Ok(Vec::new()),
            },
            Message::Load => {
                return Ok(vec![Effect::Read {
                    paths: self.paths(),
                }]);
            }
            Message::Settings { sources } => return Ok(self.configure(&sources)),
            Message::Key { key } => return self.key(&key),
            Message::Resize { area } => self.area = area,
        }
        Ok(vec![self.desk()])
    }
}

impl Package for Manager {
    type Config = Config;
    type Message = Message;
    type Effect = Effect;
    type State = Manager;
    type Error = String;

    fn new(config: Config) -> Result<Self, String> {
        let settings = toml::from_str(WM_DEFAULTS).map_err(|error| error.to_string())?;
        Ok(Self {
            windows: Vec::new(),
            home: config.home,
            settings,
            next: 1,
            top: 0,
            active: 1,
            focused: None,
            area: Area::default(),
        })
    }

    fn step(&mut self, message: Message) -> Result<Vec<Effect>, String> {
        self.apply(message)
    }

    fn save(&self) -> Manager {
        self.clone()
    }

    fn restore(state: Manager) -> Result<Self, String> {
        Ok(state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manager() -> Manager {
        Manager::new(Config {
            home: "/home/visitor".into(),
        })
        .unwrap_or_else(|error| panic!("{error}"))
    }

    fn step(wm: &mut Manager, message: Message) -> Vec<Effect> {
        wm.step(message).unwrap_or_else(|error| panic!("{error}"))
    }

    fn desk(effects: &[Effect]) -> Option<&Desk> {
        effects.iter().find_map(|effect| match effect {
            Effect::Render(desk) => Some(desk),
            _ => None,
        })
    }

    #[test]
    fn reads_layers_and_keeps_last_good() {
        let mut wm = manager();
        let read = step(&mut wm, Message::Load);
        assert!(
            matches!(&read[..], [Effect::Read { paths }] if paths[1] == "/home/visitor/.config/wm.toml")
        );
        let source = |text: &str| Source {
            path: "/home/visitor/.config/wm.toml".into(),
            text: text.into(),
        };
        let effects = step(
            &mut wm,
            Message::Settings {
                sources: vec![source(
                    "gap = 4\n[bind]\nq = 'none'\nx = 'open edit notes'\n",
                )],
            },
        );
        let shown = desk(&effects).unwrap_or_else(|| panic!("no render"));
        assert!(shown.grabs.keys.contains(&" ".to_owned()));
        assert!(!shown.grabs.keys.contains(&"q".to_owned()));
        assert!(matches!(
            &step(&mut wm, Message::Key { key: "x".into() })[..],
            [Effect::Open { program, args }] if program == "edit" && args == &["notes"]
        ));
        let effects = step(
            &mut wm,
            Message::Settings {
                sources: vec![source("gap = 400\n")],
            },
        );
        assert!(
            matches!(&effects[0], Effect::Problems { problems } if problems[0].contains(":1: gap"))
        );
        assert_eq!(wm.settings.gap, 4);
    }

    #[test]
    fn keys_drive_windows() {
        let mut wm = manager();
        step(
            &mut wm,
            Message::Resize {
                area: Area {
                    width: 1200.0,
                    height: 800.0,
                },
            },
        );
        step(
            &mut wm,
            Message::Create {
                pid: 7,
                title: "sh".into(),
                workspace: Some(2),
                rect: None,
            },
        );
        assert!(matches!(
            &step(&mut wm, Message::Key { key: "q".into() })[..],
            [Effect::Stop { pid: 7 }]
        ));
        let effects = step(&mut wm, Message::Key { key: "1".into() });
        assert_eq!(desk(&effects).map(|shown| shown.workspace), Some(1));
        assert!(matches!(
            &step(&mut wm, Message::Key { key: " ".into() })[..],
            [Effect::Exec { program, .. }] if program == "picker"
        ));
        assert!(step(&mut wm, Message::Key { key: "z".into() }).is_empty());
    }
}
