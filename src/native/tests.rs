use crate::{
    Area, Config, Desk, Direction, Effect, Manager, Message, Placement, Rect, WindowState,
};
use topsi_core::Package;

fn manager() -> Manager {
    let mut wm = Manager::new(Config {
        gap: Some(10.0),
        workspaces: None,
    })
    .unwrap_or_else(|error| panic!("{error}"));
    send(
        &mut wm,
        Message::Resize {
            area: Area {
                width: 1000.0,
                height: 600.0,
            },
        },
    );
    wm
}

fn send(wm: &mut Manager, message: Message) -> Vec<Effect> {
    wm.step(message).unwrap_or_else(|error| panic!("{error}"))
}

fn desk(wm: &mut Manager) -> Desk {
    let effects = send(wm, Message::Configure { gap: 10.0 });
    match effects.into_iter().next() {
        Some(Effect::Render(desk)) => desk,
        _ => panic!("expected a render"),
    }
}

fn open(wm: &mut Manager, pid: u32, workspace: Option<u32>, rect: Option<Placement>) -> u32 {
    let effects = send(
        wm,
        Message::Create {
            pid,
            title: "Window".to_owned(),
            workspace,
            rect,
        },
    );
    match effects.first() {
        Some(Effect::Opened { id }) => *id,
        _ => panic!("expected an id"),
    }
}

fn rect(wm: &mut Manager, id: u32) -> Option<Rect> {
    desk(wm)
        .windows
        .iter()
        .find(|item| item.id == id)
        .map(|item| item.rect)
}

#[test]
fn new_windows_open_beside_the_last_one_and_take_focus() {
    let mut wm = manager();
    let first = open(&mut wm, 2, None, None);
    let second = open(&mut wm, 3, None, None);
    assert!(
        rect(&mut wm, first)
            == Some(Rect {
                x: 10.0,
                y: 10.0,
                w: 720.0,
                h: 440.0
            })
    );
    assert!(rect(&mut wm, second).is_some_and(|rect| rect.x == 40.0 && rect.y == 40.0));
    assert_eq!(desk(&mut wm).focused, Some(second));
}

#[test]
fn windows_stay_inside_the_area_and_keep_a_minimum_size() {
    let mut wm = manager();
    let id = open(&mut wm, 2, None, None);
    let rect_change = Placement {
        x: Some(5000.0),
        y: Some(-50.0),
        w: Some(10.0),
        h: Some(10.0),
    };
    send(
        &mut wm,
        Message::Move {
            id,
            rect: rect_change,
        },
    );
    assert!(
        rect(&mut wm, id)
            == Some(Rect {
                x: 720.0,
                y: 0.0,
                w: 280.0,
                h: 160.0
            })
    );
}

#[test]
fn closing_asks_to_stop_the_process_and_removal_refocuses() {
    let mut wm = manager();
    let first = open(&mut wm, 2, None, None);
    let second = open(&mut wm, 3, None, None);
    let effects = send(&mut wm, Message::Close { id: second });
    assert!(matches!(effects.as_slice(), [Effect::Stop { pid: 3 }]));
    assert!(rect(&mut wm, second).is_some());
    send(&mut wm, Message::Remove { id: second });
    assert!(rect(&mut wm, second).is_none());
    assert_eq!(desk(&mut wm).focused, Some(first));
    assert!(send(&mut wm, Message::Remove { id: second }).is_empty());
}

#[test]
fn minimize_maximize_and_workspaces_change_what_is_visible_and_focused() {
    let mut wm = manager();
    let editor = open(&mut wm, 4, Some(2), None);
    assert_eq!(desk(&mut wm).workspace, 2);
    send(&mut wm, Message::SwitchWorkspace { workspace: 1 });
    assert_eq!(desk(&mut wm).focused, None);
    send(&mut wm, Message::Focus { id: editor });
    assert_eq!(desk(&mut wm).workspace, 2);
    let minimized = Message::SetState {
        id: editor,
        state: WindowState::Minimized,
    };
    send(&mut wm, minimized);
    assert_eq!(desk(&mut wm).focused, None);
    send(&mut wm, Message::Focus { id: editor });
    let state = desk(&mut wm).windows.first().map(|item| item.state);
    assert!(state == Some(WindowState::Normal));
    let invalid = wm.step(Message::SwitchWorkspace { workspace: 3 });
    assert!(invalid.is_err_and(|error| error == "INVALID_WORKSPACE"));
}

#[test]
fn focus_moves_toward_the_nearest_window_in_a_direction() {
    let mut wm = manager();
    let at = |x: f64| {
        Some(Placement {
            x: Some(x),
            y: Some(0.0),
            w: Some(300.0),
            h: Some(200.0),
        })
    };
    let left = open(&mut wm, 2, None, at(0.0));
    let right = open(&mut wm, 3, None, at(600.0));
    for (direction, expected) in [
        (Direction::Left, left),
        (Direction::Left, left),
        (Direction::Right, right),
    ] {
        send(&mut wm, Message::FocusToward { direction });
        assert_eq!(desk(&mut wm).focused, Some(expected));
    }
}
