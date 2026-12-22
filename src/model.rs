use crate::geometry::{clamp, distance, merge};
use crate::settings::WM_DEFAULTS;
use crate::{
    Area, Config, Direction, Effect, Message, Placement, Rect, Settings, WindowInfo, WindowState,
};
use serde::{Deserialize, Serialize};
use topsi_core::Package;
use tsify::Tsify;

#[derive(Clone, Serialize, Deserialize, Tsify)]
pub struct Manager {
    pub(crate) windows: Vec<WindowInfo>,
    pub(crate) home: String,
    pub(crate) settings: Settings,
    pub(crate) next: u32,
    pub(crate) top: u32,
    pub(crate) active: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub(crate) focused: Option<u32>,
    pub(crate) area: Area,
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

    pub(crate) fn apply(&mut self, message: Message) -> Result<Vec<Effect>, String> {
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
