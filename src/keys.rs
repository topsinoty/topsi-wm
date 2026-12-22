use crate::action::{Action, event_key};
use crate::model::Manager;
use crate::settings::{self, WM, WM_DEFAULTS};
use crate::{Desk, Effect, Grabs, Message, Source};

impl Manager {
    pub(crate) fn desk(&self) -> Effect {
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

    pub(crate) fn paths(&self) -> Vec<String> {
        vec![
            "/etc/wm.toml".into(),
            format!("{}/.config/wm.toml", self.home),
        ]
    }

    pub(crate) fn configure(&mut self, sources: &[Source]) -> Vec<Effect> {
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

    pub(crate) fn key(&mut self, key: &str) -> Result<Vec<Effect>, String> {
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
}
