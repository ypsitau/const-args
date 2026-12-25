//-----------------------------------------------------------------------------
// Args
//-----------------------------------------------------------------------------
pub struct Args<'a> {
    line: &'a str,
    ibyte_cur: usize,
}

impl<'a> Args<'a> {
    pub fn new(line: &'a str) -> Self {
        Self { line, ibyte_cur: 0 }
    }
}

impl<'a> Iterator for Args<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<Self::Item> {
        #[derive(Clone, Copy)]
        enum State {
            Normal,
            Quoted,
            DblQuoted,
        }
        let line = self.line;
        let mut state = State::Normal;
        while self.ibyte_cur < line.len() {
            let ch = line[self.ibyte_cur..].chars().next().unwrap();
            if !ch.is_whitespace() {
                break;
            }
            self.ibyte_cur += ch.len_utf8();
        }
        if self.ibyte_cur == line.len() {
            return None;
        }
        let ibyte_start = self.ibyte_cur;
        while self.ibyte_cur < line.len() {
            let ch = line[self.ibyte_cur..].chars().next().unwrap();
            let ibyte_next = self.ibyte_cur + ch.len_utf8();
            match state {
                State::Normal => match ch {
                    '\'' => {
                        state = State::Quoted;
                    }
                    '"' => {
                        state = State::DblQuoted;
                    }
                    ch if ch.is_whitespace() => {
                        let rtn = &line[ibyte_start..self.ibyte_cur];
                        self.ibyte_cur = ibyte_next;
                        return Some(rtn);
                    }
                    _ => {}
                },
                State::Quoted => {
                    if ch == '\'' {
                        state = State::Normal;
                    }
                }
                State::DblQuoted => {
                    if ch == '"' {
                        state = State::Normal;
                    }
                }
            }
            self.ibyte_cur = ibyte_next;
        }
        Some(&line[ibyte_start..self.ibyte_cur])
    }
}

#[allow(dead_code)]
pub fn is_quoted(s: &str) -> bool {
    matches!(s.chars().next(), Some('"') | Some('\''))
}

#[allow(dead_code)]
pub fn unquote(s: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = s.strip_prefix(quote).and_then(|s| s.strip_suffix(quote)) {
            return inner;
        }
    }
    s
}
