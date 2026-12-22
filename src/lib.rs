mod action;
mod geometry;
mod keys;
mod model;
mod settings;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tsify::Tsify;

pub use model::Manager;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Tsify)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Tsify)]
pub struct Placement {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub x: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub y: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub w: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub h: Option<f64>,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize, Tsify)]
pub struct Area {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub enum WindowState {
    Normal,
    Maximized,
    Minimized,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Clone, Serialize, Deserialize, Tsify)]
pub struct WindowInfo {
    pub id: u32,
    pub pid: u32,
    pub title: String,
    pub workspace: u32,
    pub rect: Rect,
    pub state: WindowState,
    pub z: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Tsify)]
pub enum Modifier {
    Alt,
    Control,
    Meta,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Tsify)]
pub struct Keys {
    pub modifier: Modifier,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Tsify)]
pub struct Settings {
    pub gap: u32,
    pub min_width: u32,
    pub workspaces: u32,
    pub page: u32,
    pub keys: Keys,
    pub bind: BTreeMap<String, String>,
}

#[derive(Clone, Serialize, Deserialize, Tsify)]
pub struct Grabs {
    pub modifier: Modifier,
    pub keys: Vec<String>,
}

#[derive(Clone, Serialize, Deserialize, Tsify)]
pub struct Source {
    pub path: String,
    pub text: String,
}

#[derive(Clone, Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub struct Desk {
    pub windows: Vec<WindowInfo>,
    pub workspace: u32,
    pub workspaces: u32,
    pub page: u32,
    pub min_width: u32,
    pub grabs: Grabs,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[tsify(optional)]
    pub focused: Option<u32>,
}

#[derive(Serialize, Deserialize, Tsify)]
pub struct Config {
    pub home: String,
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub enum Message {
    Create {
        pid: u32,
        title: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[tsify(optional)]
        workspace: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[tsify(optional)]
        rect: Option<Placement>,
    },
    Focus {
        id: u32,
    },
    Move {
        id: u32,
        rect: Placement,
    },
    SetState {
        id: u32,
        state: WindowState,
    },
    SetTitle {
        id: u32,
        title: String,
    },
    Close {
        id: u32,
    },
    Remove {
        id: u32,
    },
    SwitchWorkspace {
        workspace: u32,
    },
    FocusToward {
        direction: Direction,
    },
    Load,
    Settings {
        sources: Vec<Source>,
    },
    Key {
        key: String,
    },
    Resize {
        area: Area,
    },
}

#[derive(Serialize, Deserialize, Tsify)]
#[serde(rename_all = "camelCase")]
pub enum Effect {
    Opened { id: u32 },
    Render(Desk),
    Stop { pid: u32 },
    Read { paths: Vec<String> },
    Problems { problems: Vec<String> },
    Exec { program: String, args: Vec<String> },
    Open { program: String, args: Vec<String> },
}

topsi_core::export!(Manager);
