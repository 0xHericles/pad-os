"""Pure-Python, deterministic 8x8 light show; doesn't know Ableton/MIDI ports."""
from __future__ import annotations

from dataclasses import dataclass
from math import exp, hypot, sin, atan2, pi
from threading import RLock
from time import monotonic
from typing import Sequence
from .protocol import pad_xy

# Indexes from APC64 native Live 12 color/palette script. The exact physical
# color of some indexes can vary from the approximate HEX preview.
PALETTE = {
    0: '#080a15', 3: '#fafaff', 5: '#ff315a', 9: '#ff9b23',
    13: '#ffe95a', 21: '#38fd9d', 37: '#55dcff', 45: '#397aff',
    49: '#9862ff', 53: '#fc54ce',
}
COLORWAYS = {
    'neon': (53, 49, 37, 45, 21),
    'sunset': (5, 9, 13, 5, 9),
    'ice': (37, 45, 3, 37, 45),
}
EFFECTS = ('ripple', 'cross', 'spiral')


@dataclass(frozen=True)
class LED:
    color: int
    behavior: int
    level: float
    # browser uses approximate RGB; hardware only gets (color index, behavior)

    def json(self) -> dict:
        return {
            'color_index': self.color,
            'behavior': self.behavior,
            'level': round(self.level, 3),
            'hex': PALETTE.get(self.color, '#8888ff'),
        }


@dataclass(frozen=True)
class Wave:
    x: int
    y: int
    start: float
    color: int
    power: float
    effect: str


class Engine:
    def __init__(self, bpm: int = 120, colorway: str = 'neon', effect: str = 'ripple'):
        self._lock = RLock()
        self.bpm = bpm
        self.colorway = colorway
        self.effect = effect
        self.waves: list[Wave] = []
        self.hit_count = 0
        self.running_since = monotonic()

    def configure(self, *, bpm=None, colorway=None, effect=None) -> None:
        with self._lock:
            if bpm is not None:
                if not isinstance(bpm, int) or not 40 <= bpm <= 240:
                    raise ValueError('BPM must be an integer from 40 to 240')
                self.bpm = bpm
            if colorway is not None:
                if colorway not in COLORWAYS:
                    raise ValueError('Unknown colorway')
                self.colorway = colorway
            if effect is not None:
                if effect not in EFFECTS:
                    raise ValueError('Unknown effect')
                self.effect = effect

    def trigger(self, pad: int, velocity: int = 100, now: float | None = None) -> None:
        if not 0 <= pad <= 63 or not 1 <= velocity <= 127:
            raise ValueError('pad=0..63 and velocity=1..127 required')
        now = monotonic() if now is None else now
        x, y = pad_xy(pad)
        with self._lock:
            cols = COLORWAYS[self.colorway]
            color = cols[(x + 2 * y + self.hit_count) % len(cols)]
            self.hit_count += 1
            self.waves.append(Wave(x, y, now, color, 0.55 + 0.45 * velocity / 127, self.effect))
            self.waves = self.waves[-32:]

    @staticmethod
    def _signal(w: Wave, x: int, y: int, age: float, speed: float) -> float:
        dx, dy = x - w.x, y - w.y
        r = speed * age
        if w.effect == 'cross':
            d = min(abs(dx), abs(dy))
            along = max(abs(dx), abs(dy))
            return exp(-((along - r) / .83) ** 2) * exp(-(d / .60) ** 2)
        if w.effect == 'spiral':
            dist = hypot(dx, dy)
            ang = atan2(dy, dx)
            # expanding ring with angular phase modulation
            displacement = 0.55 * sin(ang * 2 + age * 4.2)
            return exp(-((dist - r - displacement) / .87) ** 2)
        return exp(-((hypot(dx, dy) - r) / .78) ** 2)

    def frame(self, now: float | None = None) -> tuple[LED, ...]:
        now = monotonic() if now is None else now
        with self._lock:
            bpm, colorway = self.bpm, self.colorway
            speed = 4.3 * (bpm / 120.0) ** .5
            self.waves = [w for w in self.waves if 0 <= now - w.start < 3.5]
            waves = tuple(self.waves)
        base = COLORWAYS[colorway][3]
        result = []
        for pad in range(64):
            x, y = pad_xy(pad)
            # Sparse, device-native pulse pattern. No pad-note MIDI is generated.
            led = LED(base, 10, .42) if (x + y * 2) % 11 == 0 else LED(0, 0, 0.)
            peak = 0.0
            best = base
            for w in waves:
                age = now - w.start
                sig = self._signal(w, x, y, age, speed)
                sig *= exp(-age / 2.2) * w.power
                if x == w.x and y == w.y and age < .24:
                    sig = max(sig, 0.95 * w.power * exp(-age / .32))
                if sig > peak:
                    peak, best = sig, w.color
            if peak > .11:
                # Channel encodes brightness (not a MIDI velocity curve).
                behavior = 6 if peak > .65 else 4 if peak > .38 else 2 if peak > .23 else 0
                led = LED(3 if peak > .84 else best, behavior, min(1, peak))
            result.append(led)
        return tuple(result)

    def status(self) -> dict:
        with self._lock:
            return {'bpm': self.bpm, 'colorway': self.colorway,
                    'effect': self.effect, 'hits': self.hit_count,
                    'active_waves': len(self.waves)}
