use crate::*;
use topsi_core::Package;

fn manager() -> Manager {
    Manager::new(Config {
        config_dir: "/home/visitor/.config".into(),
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
        matches!(&read[..], [Effect::Read(paths)] if paths[1] == "/home/visitor/.config/wm.toml")
    );
    let source = |text: &str| Source {
        path: "/home/visitor/.config/wm.toml".into(),
        text: text.into(),
    };
    let effects = step(
        &mut wm,
        Message::Settings(vec![source(
            "gap = 4\n[bind]\nq = 'none'\nx = 'open edit notes'\nSpace = 'exec picker'\n",
        )]),
    );
    let shown = desk(&effects).unwrap_or_else(|| panic!("no render"));
    assert!(shown.grabs.keys.contains(&" ".to_owned()));
    assert!(!shown.grabs.keys.contains(&"q".to_owned()));
    assert!(matches!(
        &step(&mut wm, Message::Key("x".into()))[..],
        [Effect::Open(Run { program, args })] if program == "edit" && args == &["notes"]
    ));
    assert!(matches!(
        &step(&mut wm, Message::Key(" ".into()))[..],
        [Effect::Exec(Run { program, .. })] if program == "picker"
    ));
    let effects = step(&mut wm, Message::Settings(vec![source("gap = 400\n")]));
    assert!(matches!(&effects[0], Effect::Problems(problems) if problems[0].contains(":1: gap")));
    assert_eq!(wm.settings.gap, 4);
}

#[test]
fn keys_drive_windows() {
    let mut wm = manager();
    step(
        &mut wm,
        Message::Resize(Area {
            width: 1200.0,
            height: 800.0,
        }),
    );
    step(
        &mut wm,
        Message::Create(Create {
            pid: 7,
            title: "sh".into(),
            workspace: Some(2),
            rect: None,
        }),
    );
    assert!(matches!(
        &step(&mut wm, Message::Key("q".into()))[..],
        [Effect::Stop(7)]
    ));
    let effects = step(&mut wm, Message::Key("1".into()));
    assert_eq!(desk(&effects).map(|shown| shown.workspace), Some(1));
    assert!(matches!(
        &step(&mut wm, Message::Key("Enter".into()))[..],
        [Effect::Open(Run { program, .. })] if program == "sh"
    ));
    assert!(step(&mut wm, Message::Key("z".into())).is_empty());
}
