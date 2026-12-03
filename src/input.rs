#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Key(pub i32);

impl Key {
    pub const A: Key = Key(4);
    pub const D: Key = Key(7);
    pub const E: Key = Key(8);
    pub const Q: Key = Key(20);
    pub const S: Key = Key(22);
    pub const W: Key = Key(26);
    pub const ESCAPE: Key = Key(41);
    pub const DOWN: Key = Key(81);
    pub const UP: Key = Key(82);
    pub const SPACE: Key = Key(44);
    pub const LEFT_SHIFT: Key = Key(225);
}
