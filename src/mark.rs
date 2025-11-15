#[derive(Debug, Clone, Copy)]
pub enum Mark {
    Wrong,
    Close,
    Exact,
}

impl Mark {
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '-' => Some(Mark::Close),
            '=' => Some(Mark::Exact),
            _ => Some(Mark::Wrong),
        }
    }
}
