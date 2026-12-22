use crate::Direction;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Focus(Direction),
    Workspace(u32),
    Close,
    Exec(Vec<String>),
    Open(Vec<String>),
    None,
}

fn rest(words: &[&str]) -> Vec<String> {
    words
        .iter()
        .skip(1)
        .map(|word| (*word).to_owned())
        .collect()
}

impl Action {
    pub fn parse(text: &str) -> Result<Self, String> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let direction = |word: &str| match word {
            "left" => Some(Direction::Left),
            "right" => Some(Direction::Right),
            "up" => Some(Direction::Up),
            "down" => Some(Direction::Down),
            _ => None,
        };
        match words.as_slice() {
            ["focus", word] => direction(word).map(Action::Focus),
            ["workspace", number] => number.parse().ok().map(Action::Workspace),
            ["close"] => Some(Action::Close),
            ["none"] => Some(Action::None),
            ["exec", program, ..] if !program.is_empty() => Some(Action::Exec(rest(&words))),
            ["open", program, ..] if !program.is_empty() => Some(Action::Open(rest(&words))),
            _ => None,
        }
        .ok_or_else(|| {
            "must be focus left|right|up|down, workspace N, close, exec PROGRAM, open PROGRAM or none"
                .to_owned()
        })
    }
}

pub fn event_key(name: &str) -> String {
    match name {
        "Space" => " ".to_owned(),
        other => other.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_actions() {
        assert_eq!(
            Action::parse("focus left"),
            Ok(Action::Focus(Direction::Left))
        );
        assert_eq!(Action::parse("workspace 2"), Ok(Action::Workspace(2)));
        assert_eq!(
            Action::parse("exec sh -l"),
            Ok(Action::Exec(vec!["sh".into(), "-l".into()]))
        );
        assert!(Action::parse("focus nowhere").is_err());
        assert_eq!(
            Action::parse("open sh"),
            Ok(Action::Open(vec!["sh".into()]))
        );
        assert!(Action::parse("exec").is_err());
        assert_eq!(event_key("Space"), " ");
    }
}
