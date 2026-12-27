//! Deterministic scripted controls, without expanding repeated input spans.

use native_runtime::Input;
use std::{fmt, str::FromStr};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InputScript {
    spans: Vec<Span>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Span {
    end: usize,
    input: Input,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScriptError {
    pub line: usize,
    pub reason: &'static str,
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "input script line {}: {}", self.line, self.reason)
    }
}

impl std::error::Error for ScriptError {}

impl InputScript {
    pub fn len(&self) -> usize {
        self.spans.last().map_or(0, |span| span.end)
    }

    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }

    /// Inputs after the last scripted tick are neutral.
    pub fn input_at(&self, tick: usize) -> Input {
        let i = self.spans.partition_point(|span| span.end <= tick);
        self.spans
            .get(i)
            .map_or_else(Input::default, |span| span.input)
    }

    fn append(&mut self, key: u8, count: usize, line: usize) -> Result<(), ScriptError> {
        if !b".lrjLRbiscp".contains(&key) {
            return Err(ScriptError {
                line,
                reason: "inputs must use only . l r j L R b i s c p",
            });
        }
        let end = self.len().checked_add(count).ok_or(ScriptError {
            line,
            reason: "script tick count overflows",
        })?;
        let input = input_for(key);
        if let Some(span) = self.spans.last_mut().filter(|span| span.input == input) {
            span.end = end;
        } else {
            self.spans.push(Span { end, input });
        }
        Ok(())
    }
}

impl FromStr for InputScript {
    type Err = ScriptError;

    /// Whitespace separates compact runs. A single control may be followed
    /// by a repeat count, such as `r*60`. A `#` starts a line comment.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut script = Self::default();
        for (index, line) in text.lines().enumerate() {
            let line_number = index + 1;
            let controls = line.split_once('#').map_or(line, |(controls, _)| controls);
            for token in controls.split_ascii_whitespace() {
                if let Some((key, count)) = token.split_once('*') {
                    let [key] = key.as_bytes() else {
                        return Err(ScriptError {
                            line: line_number,
                            reason: "repeat needs one input action",
                        });
                    };
                    let count = count
                        .parse::<usize>()
                        .ok()
                        .filter(|_| count.bytes().all(|b| b.is_ascii_digit()))
                        .filter(|&n| n > 0)
                        .ok_or(ScriptError {
                            line: line_number,
                            reason: "repeat count must be a positive integer",
                        })?;
                    script.append(*key, count, line_number)?;
                } else {
                    for key in token.bytes() {
                        script.append(key, 1, line_number)?;
                    }
                }
            }
        }
        Ok(script)
    }
}

fn input_for(key: u8) -> Input {
    Input {
        left: matches!(key, b'l' | b'L'),
        right: matches!(key, b'r' | b'R'),
        jump: matches!(key, b'j' | b'L' | b'R'),
        jump_held: matches!(key, b'j' | b'L' | b'R'),
        bubble: key == b'b',
        interact: key == b'i',
        spin: key == b's',
        crouch: key == b'c',
        ground_pound: key == b'p',
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ability_controls_are_available_in_authored_scripts() {
        let script: InputScript = "s c*2 p".parse().unwrap();
        assert!(script.input_at(0).spin);
        assert!(script.input_at(1).crouch && script.input_at(2).crouch);
        assert!(script.input_at(3).ground_pound);
        assert_eq!(script.input_at(4), Input::default());
    }
}
