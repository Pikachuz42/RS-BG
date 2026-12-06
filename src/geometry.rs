#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
}

pub fn centered(mon: (i32, i32, i32, i32), w: i32, h: i32) -> (i32, i32) {
    let (x, y, mon_w, mon_h) = mon;
    (x + (mon_w - w) / 2, y + (mon_h - h) / 2)
}

#[cfg(test)]
mod tests {
    use super::centered;

    #[test]
    fn centers_on_monitor() {
        assert_eq!(centered((0, 0, 5120, 1440), 2560, 1440), (1280, 0));
        assert_eq!(centered((1920, 0, 5120, 1440), 1920, 1080), (3520, 180));
    }
}
