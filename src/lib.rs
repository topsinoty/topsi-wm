mod action;
mod geometry;
mod keys;
mod model;
mod settings;
#[cfg(test)]
mod tests;

wit_bindgen::generate!({
    path: "../../os/share/interfaces/window@1.wit",
    world: "window",
    additional_derives: [serde::Deserialize],
    generate_all,
});

pub use exports::topsi::window::manager::{
    Area, Config, Create, Desk, Direction, Effect, Grabs, Message, Move, Placement, Rect, Run,
    SetState, SetTitle, Settings, Source, State as Manager, WindowInfo, WindowState,
};

topsi_core::component!(Manager, exports::topsi::window::manager);
