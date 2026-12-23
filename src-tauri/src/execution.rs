//! Шаги для конкретных примеров из уроков. Они добавляются только в представление
//! страницы и не меняют отпечаток урока в сохранённых черновиках.
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Frame {
    pub line: usize,
    pub action: Action,
    pub values: Vec<(&'static str, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Bind,
    Assign,
    Shadow,
    Yes,
    No,
    Print,
    Break,
    Next,
    End,
}

pub fn steps(id: &str, index: usize) -> Vec<Frame> {
    use Action::*;
    let mut frames = Vec::new();
    let mut add = |line, action, values: &[(&'static str, i32)]| {
        frames.push(Frame { line, action, values: values.to_vec() });
    };
    match (id, index) {
        ("s0-05-mutability", 3) | ("s0-07-arithmetic", 3) => {
            let (name, before, after) = if id == "s0-05-mutability" { ("score", 5, 6) } else { ("coins", 10, 15) };
            add(2, Bind, &[(name, before)]);
            add(3, Print, &[(name, before)]);
            add(4, Assign, &[(name, after)]);
            add(5, Print, &[(name, after)]);
        }
        ("s0-07-arithmetic", 2) => {
            let values = [("boxes", 3), ("bolts_in_box", 8), ("bolts", 24)];
            add(2, Bind, &values[..1]);
            add(3, Bind, &values[..2]);
            add(4, Bind, &values);
            add(5, Print, &values);
        }
        ("s1-04-shadowing", 1 | 2) => {
            add(2, Bind, &[("bolts", 8)]);
            add(3, if index == 1 { Shadow } else { Assign }, &[("bolts", 6)]);
            add(4, Print, &[("bolts", 6)]);
        }
        ("s1-08-if", 2 | 3) => {
            let values = [("stock", if index == 2 { 2 } else { 5 })];
            add(2, Bind, &values);
            add(3, if index == 2 { Yes } else { No }, &values);
            if index == 2 {
                add(4, Print, &values);
            }
            add(6, Print, &values);
        }
        ("s1-10-loop", 2) => {
            add(2, Bind, &[("packed", 0)]);
            for packed in 1..=3 {
                let values = [("packed", packed)];
                add(4, Assign, &values);
                add(5, Print, &values);
                add(6, if packed == 3 { Yes } else { No }, &values);
            }
            add(7, Break, &[("packed", 3)]);
            add(10, Print, &[("packed", 3)]);
        }
        ("s1-11-while", 1 | 2) => {
            let mut left = if index == 1 { 3 } else { 0 };
            add(2, Bind, &[("left", left)]);
            while left > 0 {
                add(3, Yes, &[("left", left)]);
                add(4, Print, &[("left", left)]);
                left -= 1;
                add(5, Assign, &[("left", left)]);
            }
            add(3, No, &[("left", left)]);
            add(7, Print, &[("left", left)]);
        }
        ("s1-12-for", 1..=3) => {
            let last = [3, 4, 6][index - 1];
            for id in 1..=last {
                let values = [("id", id)];
                add(2, Next, &values);
                if index == 3 {
                    add(3, if id % 2 == 0 { Yes } else { No }, &values);
                    if id % 2 == 0 {
                        add(4, Print, &values);
                    }
                } else {
                    add(3, Print, &values);
                }
            }
            add(2, End, &[]);
        }
        _ => {}
    }
    frames
}
