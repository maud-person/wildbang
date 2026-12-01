//! Command-line arguments, read against a list of declarations.
//!
//! An argument is declared once: its name, a line of help, what value it takes, and its default. The reader,
//! the checks and `--help` all come from that list, so none of them can say something the others do not.

use std::fmt;

/// What value an argument takes.
#[derive(Clone, Copy, Debug)]
pub enum Value {
    /// None: the argument is there or it is not.
    Flag,
    /// One of these.
    Choice(&'static [&'static str]),
    /// A whole number, from the first to the last.
    Integer(u64, u64),
    /// Any text.
    Text,
}

/// One argument, declared.
#[derive(Clone, Copy, Debug)]
pub struct Arg {
    /// As it is typed: `--name`.
    pub name: &'static str,
    /// One line on what it does.
    pub help: &'static str,
    pub value: Value,
    /// What it is when it is not given. A flag is off; the others, without one, are absent.
    pub default: Option<&'static str>,
}

impl Arg {
    /// Its value, as `--help` shows it after the name.
    fn placeholder(&self) -> String {
        match self.value {
            Value::Flag => String::new(),
            Value::Choice(choices) => format!(" {{{}}}", choices.join("|")),
            Value::Integer(least, most) => format!(" {{{least}..{most}}}"),
            Value::Text => " \"text\"".into(),
        }
    }

    /// Its kind of value, in words.
    fn kind(&self) -> String {
        match self.value {
            Value::Flag => "a flag".to_string(),
            Value::Choice(choices) => format!("one of {}", choices.join(", ")),
            Value::Integer(least, most) => format!("a whole number from {least} to {most}"),
            Value::Text => "text".to_string(),
        }
    }

    /// Its kind of value and its default, in words.
    fn detail(&self) -> String {
        let kind = self.kind();
        match (self.value, self.default) {
            (Value::Flag, _) => format!("{kind}; off unless given"),
            (_, Some(default)) => format!("{kind}; {default} unless given"),
            (_, None) => format!("{kind}; no default"),
        }
    }

    /// Whether a value is one this argument takes.
    fn check(&self, value: &str) -> Result<(), Mistake> {
        let fits = match self.value {
            Value::Flag | Value::Text => true,
            Value::Choice(choices) => choices.contains(&value),
            Value::Integer(least, most) => value.parse::<u64>().is_ok_and(|n| (least..=most).contains(&n)),
        };
        if fits { Ok(()) } else { Err(Mistake(format!("{} takes {}, not \"{value}\"", self.name, self.kind()))) }
    }
}

/// What was wrong with the arguments, in a line.
#[derive(Debug)]
pub struct Mistake(pub String);

impl fmt::Display for Mistake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The arguments as they were given, checked against their declarations.
pub struct Given {
    declared: &'static [Arg],
    values: Vec<(&'static str, String)>,
    /// What was given without a name, in order.
    pub bare: Vec<String>,
}

impl Given {
    /// Read arguments against their declarations: `--name`, `--name value` or `--name=value`.
    pub fn read(declared: &'static [Arg], args: impl IntoIterator<Item = String>) -> Result<Given, Mistake> {
        let mut given = Given { declared, values: Vec::new(), bare: Vec::new() };
        let mut args = args.into_iter();
        while let Some(word) = args.next() {
            if !word.starts_with("--") {
                given.bare.push(word);
                continue;
            }
            let (name, attached) = match word.split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (word.as_str(), None),
            };
            let arg = declared
                .iter()
                .find(|arg| arg.name == name)
                .ok_or_else(|| Mistake(format!("{name} is not an argument; --help lists them")))?;
            let value = match (arg.value, attached) {
                (Value::Flag, None) => String::new(),
                (Value::Flag, Some(_)) => {
                    return Err(Mistake(format!("{name} is a flag and takes no value")));
                }
                (_, Some(value)) => value,
                (_, None) => args.next().ok_or_else(|| Mistake(format!("{name} wants a value: {}", arg.kind())))?,
            };
            arg.check(&value)?;
            given.values.retain(|(other, _)| *other != arg.name);
            given.values.push((arg.name, value));
        }
        Ok(given)
    }

    /// Whether nothing at all was given, named or bare.
    pub fn nothing(&self) -> bool {
        self.values.is_empty() && self.bare.is_empty()
    }

    /// Whether a flag was given.
    pub fn flag(&self, name: &str) -> bool {
        self.values.iter().any(|(other, _)| *other == name)
    }

    /// An argument's value: as given, or else its default.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.said(name).or_else(|| self.declared.iter().find(|arg| arg.name == name)?.default)
    }

    /// An argument's value as given, and nothing where it was not: its default is not put in.
    pub fn said(&self, name: &str) -> Option<&str> {
        self.values.iter().find(|(other, _)| *other == name).map(|(_, value)| value.as_str())
    }

    /// The value of an argument declared with a default: as given, or else that default, which is said only in its
    /// declaration.
    pub fn defaulted(&self, name: &str) -> &str {
        self.value(name).unwrap_or_else(|| panic!("{name} is declared with a default"))
    }

    /// The value of a whole-number argument declared with a default, as `defaulted`.
    pub fn whole(&self, name: &str) -> u64 {
        self.defaulted(name).parse().unwrap_or_else(|_| panic!("{name} is declared a whole number"))
    }

    /// An argument's value as a whole number. Its declaration has checked that it is one.
    pub fn integer(&self, name: &str) -> Option<u64> {
        self.value(name)?.parse().ok()
    }
}

/// The help: every declared argument, with its values and its default.
pub fn help(program: &str, declared: &[Arg]) -> String {
    let heads: Vec<String> = declared.iter().map(|arg| format!("{}{}", arg.name, arg.placeholder())).collect();
    let width = heads.iter().map(String::len).max().unwrap_or(0);
    let mut text = format!("{program} [arguments] [program]\n\n");
    for (arg, head) in declared.iter().zip(&heads) {
        text += &format!("  {head:<width$}  {}\n", arg.help);
        text += &format!("  {:<width$}  {}\n", "", arg.detail());
    }
    text
}
