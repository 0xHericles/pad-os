//! Logical coordinates are row-major with the origin at the top left.
//! All animation time comes from the caller's monotonic clock.

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    fn scale(self, intensity: f64) -> Self {
        let channel = |x| (f64::from(x) * intensity).round() as u8;
        Self::new(channel(self.r), channel(self.g), channel(self.b))
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Position {
    pub x: u8,
    pub y: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PadEvent {
    Pressed { position: Position, velocity: u8 },
    Released { position: Position },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Frame {
    width: u8,
    height: u8,
    pixels: Vec<Color>,
}

impl Frame {
    pub(crate) fn black(width: u8, height: u8) -> Self {
        Self {
            width,
            height,
            pixels: vec![Color::default(); usize::from(width) * usize::from(height)],
        }
    }
    pub fn width(&self) -> u8 {
        self.width
    }
    pub fn height(&self) -> u8 {
        self.height
    }
    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }
    /// Changed logical pixels in row-major order. A missing or resized prior
    /// frame requires a full refresh. Drivers may further deduplicate changes
    /// after converting to their hardware palette.
    pub fn changes<'a>(
        &'a self,
        previous: Option<&'a Frame>,
    ) -> impl Iterator<Item = (Position, Color)> + 'a {
        let previous = previous.filter(|f| (f.width, f.height) == (self.width, self.height));
        let width = usize::from(self.width);
        self.pixels
            .iter()
            .copied()
            .enumerate()
            .filter_map(move |(i, color)| {
                if previous.is_some_and(|f| f.pixels[i] == color) {
                    return None;
                }
                Some((
                    Position {
                        x: (i % width) as u8,
                        y: (i / width) as u8,
                    },
                    color,
                ))
            })
    }

    pub fn get(&self, position: Position) -> Option<Color> {
        if position.x >= self.width || position.y >= self.height {
            return None;
        }
        Some(
            self.pixels
                [usize::from(position.y) * usize::from(self.width) + usize::from(position.x)],
        )
    }
}

#[derive(Clone, Copy)]
struct Wave {
    origin: Position,
    start_ms: u64,
    velocity: u8,
}

/// One ripple per origin bounds work by grid area, even on repeated input.
#[derive(Clone)]
pub struct Engine {
    width: u8,
    height: u8,
    color: Color,
    duration_ms: u64,
    waves: Vec<Option<Wave>>,
}

impl Engine {
    pub fn new(width: u8, height: u8, color: Color, duration_ms: u64) -> Self {
        Self {
            width,
            height,
            color,
            duration_ms: duration_ms.max(1),
            waves: vec![None; usize::from(width) * usize::from(height)],
        }
    }

    pub fn trigger(&mut self, origin: Position, velocity: u8, now_ms: u64) {
        if origin.x < self.width && origin.y < self.height && velocity > 0 {
            let index = usize::from(origin.y) * usize::from(self.width) + usize::from(origin.x);
            self.waves[index] = Some(Wave {
                origin,
                start_ms: now_ms,
                velocity: velocity.min(127),
            });
        }
    }

    pub fn clear(&mut self) {
        self.waves.fill(None);
    }

    pub fn frame(&self, now_ms: u64) -> Frame {
        let mut pixels = vec![Color::default(); self.waves.len()];
        let reach = f64::from(self.width.saturating_sub(1))
            .hypot(f64::from(self.height.saturating_sub(1)))
            .max(1.0);
        for wave in self.waves.iter().flatten() {
            let Some(age) = now_ms.checked_sub(wave.start_ms) else {
                continue;
            };
            if age >= self.duration_ms {
                continue;
            }
            let progress = age as f64 / self.duration_ms as f64;
            let radius = reach * progress;
            for y in 0..self.height {
                for x in 0..self.width {
                    let distance = (f64::from(x) - f64::from(wave.origin.x))
                        .hypot(f64::from(y) - f64::from(wave.origin.y));
                    let edge = (1.0 - (distance - radius).abs()).max(0.0);
                    let color = self
                        .color
                        .scale(edge * (1.0 - progress) * f64::from(wave.velocity) / 127.0);
                    let pixel =
                        &mut pixels[usize::from(y) * usize::from(self.width) + usize::from(x)];
                    pixel.r = pixel.r.max(color.r);
                    pixel.g = pixel.g.max(color.g);
                    pixel.b = pixel.b.max(color.b);
                }
            }
        }
        Frame {
            width: self.width,
            height: self.height,
            pixels,
        }
    }
}
