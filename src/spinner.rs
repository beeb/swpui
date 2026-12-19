const FRAMES: &[char] = &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

#[derive(Debug, Default)]
pub struct SpinnerState {
    tick: usize,
}

impl SpinnerState {
    pub fn tick(&mut self) {
        self.tick = self.tick.wrapping_add(1);
    }

    #[must_use]
    pub fn frame(&self) -> char {
        FRAMES[(self.tick / 2) % FRAMES.len()]
    }
}
