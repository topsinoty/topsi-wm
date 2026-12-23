use crate::Source;
use crate::action::Action;
use serde::de::DeserializeOwned;
use toml::{Table, Value};

pub enum Rule {
    Int(i64, i64),
    Choice(&'static [&'static str]),
    Actions,
    Table(&'static [(&'static str, Rule)]),
}

pub const WM: Rule = Rule::Table(&[
    ("gap", Rule::Int(0, 64)),
    ("min_width", Rule::Int(320, 4000)),
    ("workspaces", Rule::Int(1, 9)),
    ("page", Rule::Int(1, 9)),
    (
        "keys",
        Rule::Table(&[("modifier", Rule::Choice(&["Alt", "Control", "Meta"]))]),
    ),
    ("bind", Rule::Actions),
]);

pub const WM_DEFAULTS: &str = include_str!("../wm.toml");

type Issue = (String, String);

fn check(value: &Value, rule: &Rule, key: &str) -> Result<(), Issue> {
    let issue = |message: String| Err((key.to_string(), message));
    match rule {
        Rule::Int(min, max) => match value.as_integer() {
            Some(number) if (*min..=*max).contains(&number) => Ok(()),
            _ => issue(format!("must be a whole number from {min} to {max}")),
        },
        Rule::Choice(options) => match value.as_str() {
            Some(text) if options.contains(&text) => Ok(()),
            _ => issue(format!("must be one of {}", options.join(", "))),
        },
        Rule::Actions => {
            let Some(table) = value.as_table() else {
                return issue("must be a table".into());
            };
            for (name, item) in table {
                let text = item.as_str().unwrap_or_default();
                Action::parse(text).map_err(|message| (name.clone(), message))?;
            }
            Ok(())
        }
        Rule::Table(fields) => {
            let Some(table) = value.as_table() else {
                return issue("must be a table".into());
            };
            if let Some(unknown) = table
                .keys()
                .find(|name| fields.iter().all(|(field, _)| field != name))
            {
                return Err((unknown.clone(), "is not a setting".into()));
            }
            for (field, inner) in *fields {
                match table.get(*field) {
                    Some(item) => check(item, inner, field)?,
                    None => return Err(((*field).into(), "is missing".into())),
                }
            }
            Ok(())
        }
    }
}

pub fn merge(base: Value, change: Value) -> Value {
    match (base, change) {
        (Value::Table(mut base), Value::Table(change)) => {
            for (key, value) in change {
                let merged = match base.remove(&key) {
                    Some(old) => merge(old, value),
                    None => value,
                };
                base.insert(key, merged);
            }
            Value::Table(base)
        }
        (_, change) => change,
    }
}

fn line_of(text: &str, key: &str) -> usize {
    text.lines()
        .position(|line| line.trim_start().starts_with(key))
        .map_or(1, |index| index + 1)
}

fn combine(sources: &[Source], rule: &Rule, defaults: &str) -> Result<Value, String> {
    let mut combined = Value::Table(defaults.parse::<Table>().map_err(|e| e.to_string())?);
    for source in sources {
        let layer = source
            .text
            .parse::<Table>()
            .map_err(|error| format!("{}: {}", source.path, error.message()))?;
        let merged = merge(combined, Value::Table(layer));
        if let Err((key, message)) = check(&merged, rule, "") {
            let line = line_of(&source.text, &key);
            return Err(format!(
                "{}:{line}: {key} {message}. The last good settings stay.",
                source.path
            ));
        }
        combined = merged;
    }
    Ok(combined)
}

fn listed(value: Value, rule: &Rule) -> Value {
    match (value, rule) {
        (Value::Table(table), Rule::Actions) => Value::Array(
            table
                .into_iter()
                .map(|(key, item)| Value::Array(vec![Value::String(key), item]))
                .collect(),
        ),
        (Value::Table(table), Rule::Table(fields)) => Value::Table(
            table
                .into_iter()
                .map(|(key, item)| {
                    let item = match fields.iter().find(|(field, _)| *field == key) {
                        Some((_, inner)) => listed(item, inner),
                        None => item,
                    };
                    (key, item)
                })
                .collect(),
        ),
        (value, _) => value,
    }
}

pub fn read<T: DeserializeOwned>(
    sources: &[Source],
    rule: &Rule,
    defaults: &str,
) -> Result<T, String> {
    combine(sources, rule, defaults).and_then(|value| {
        listed(value, rule)
            .try_into::<T>()
            .map_err(|error| error.message().to_string())
    })
}

pub fn load<T: DeserializeOwned>(
    sources: &[Source],
    rule: &Rule,
    defaults: &str,
    last: T,
) -> (T, Option<String>) {
    match read(sources, rule, defaults) {
        Ok(value) => (value, None),
        Err(problem) => (last, Some(problem)),
    }
}
