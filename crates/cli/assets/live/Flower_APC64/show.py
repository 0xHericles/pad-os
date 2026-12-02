"""Flower light cues. Times are monotonic seconds. Pad zero is bottom left."""
from math import atan2, cos, hypot, isfinite, pi, sqrt

# Each row is in physical MIDI order, beginning at the bottom of the grid.
ROWS = (
    "reese reese reese reese guitar guitar guitar guitar",
    "reese reese bass sine piano piano piano piano",
    "bass bass bass bass guitar guitar guitar guitar",
    "sine sine sine sine piano piano piano piano",
    "synth synth synth synth kick snare hat impact",
    "synth2 synth2 synth2 synth2 fill fill snare hat",
    "arp arp arp arp piano piano brass chillpad",
    "brass brass chillpad chillpad guitar guitar guitar guitar",
)
VOICES = tuple(voice for row in ROWS for voice in row.split())
PALETTES = {
    'reese': 53, 'bass': 53, 'sine': 49, 'guitar': 49, 'chillpad': 49,
    'piano': 33, 'arp': 33, 'hat': 33, 'brass': 8, 'synth': 8, 'snare': 8,
    'synth2': 61, 'impact': 61, 'kick': 9, 'fill': 9,
}
SWATCHES = tuple(PALETTES[voice] for voice in VOICES)
IDLE = tuple((0x93, pad, color) for pad, color in enumerate(SWATCHES))

# Geometry doesn't depend on the musical clock. Positive dy points down.
def geometry(origin, target):
    dx = target % 8 - origin % 8
    dy = origin // 8 - target // 8
    return dx, dy, hypot(dx, dy), atan2(dy, dx)

GEOMETRY = tuple(tuple(geometry(origin, target) for target in range(64))
                 for origin in range(64))

def ridge(delta, width):
    return max(0.0, 1.0 - abs(delta) / width)

def shape(voice, point, phase):
    dx, dy, distance, angle = point
    if voice in ('reese', 'bass', 'sine'):
        return ridge(dx, 1.18) * ridge(abs(dy) - 3.5 * phase, 1.35)
    if voice == 'guitar':
        return ridge(dy, 1.14) * ridge(abs(dx) - 4.4 * phase, 1.35)
    if voice in ('piano', 'arp'):
        lead = hypot(abs(dx) - 2.8 * phase, dy + 3.9 * phase)
        echo = hypot(abs(dx) - 1.9 * phase, dy + 2.5 * phase)
        return max(ridge(lead, 1.32), 0.45 * ridge(echo, 1.24))
    if voice in ('brass', 'chillpad'):
        petals = abs(cos(2.0 * angle)) ** 3
        return ridge(distance - 3.4 * phase, 1.15) * (0.23 + 0.77 * petals)
    if voice in ('synth', 'synth2'):
        return ridge(abs(dy) - abs(dx), 1.2) * ridge(distance - 4.1 * phase, 1.4)
    if voice == 'kick':
        return ridge(distance - 2.25 * phase, 1.12)
    if voice == 'snare':
        return max(ridge(dx, 0.9), ridge(dy, 0.9)) * ridge(distance - 2.9 * phase, 1.15)
    if voice == 'hat':
        return ridge(abs(dx) - abs(dy), 0.8) * ridge(distance - 0.4 - 1.65 * phase, 1.15)
    if voice == 'fill':
        return ridge(dy + 0.45 * dx, 1.05) * ridge(abs(dx) - 4.5 * phase, 1.32)
    spiral = 0.5 + 0.5 * cos(2.0 * angle + 0.88 * distance - 1.56 * pi * phase)
    return ridge(distance - 7.1 * phase, 1.32) * (0.24 + 0.76 * spiral ** 2)

class Show:
    """Compose per-pad cues and optional playing Live clips without sending MIDI."""

    def __init__(self, timings):
        pads = sorted(timings['pads'], key=lambda pad: pad['id'])
        if [p['id'] for p in pads] != list(range(64)):
            raise ValueError('Flower requires one timing entry per physical pad')
        self._timings = [(p['duration_ms'] / 1000., p['gate'], p['release_ms'] / 1000.)
                         for p in pads]
        if any(duration <= 0 or tail < 0 for duration, _, tail in self._timings):
            raise ValueError('Invalid sample timing')
        self._active = {}

    def clear(self):
        self._active.clear()

    def press(self, pad, velocity, now):
        if 0 <= pad < 64 and 0 < velocity <= 127:
            self._active[pad] = (now, 0.70 + 0.30 * velocity / 127., None)
        elif velocity == 0:
            self.release(pad, now)

    def release(self, pad, now):
        if pad in self._active and self._timings[pad][1]:
            start, strength, released = self._active[pad]
            if released is None:
                self._active[pad] = (start, strength, now)

    def frame(self, now, clips=()):
        # Output 0x93 through 0x96 selects APC64 static levels 60–100%.
        strengths = [0.0] * 64
        colors = list(SWATCHES)
        def paint(index, amount, color):
            if amount > strengths[index] and amount >= 0.10:
                strengths[index] = amount
                colors[index] = color

        for origin, (start, velocity, released) in tuple(self._active.items()):
            duration, gated, release = self._timings[origin]
            elapsed = now - start
            if elapsed < 0:
                continue
            if elapsed >= duration or (released is not None and now >= released + release):
                del self._active[origin]
                continue
            phase = elapsed / duration
            gain = velocity
            if gated and released is not None:
                gain *= min(1., max(0., 1. - (now - released) / release))
            voice, color = VOICES[origin], SWATCHES[origin]
            # The marker persists for the sample. The geometry follows its playhead.
            paint(origin, gain * (0.68 + 0.32 * (1. - phase)), color)
            envelope = gain * (0.5 + 0.5 * sqrt(1. - phase))
            for target, point in enumerate(GEOMETRY[origin]):
                paint(target, envelope * shape(voice, point, phase), color)

        # Session reads the actual Live clip playhead. The moving marker occupies
        # the playing slot's row and the slot itself remains lit until it stops.
        for origin, phase in clips:
            if not 0 <= origin < 64 or not isfinite(phase):
                continue
            phase = min(1., max(0., phase))
            color = SWATCHES[origin]
            offset = min(7., phase * 8.)
            column = int(offset)
            base = origin - origin % 8
            paint(base + column, 0.98 - 0.32 * (offset - column), color)
            if column < 7:
                paint(base + column + 1, 0.55 * (offset - column), color)
            paint(origin, 0.80, color)

        def level(strength):
            if strength >= 0.77:
                return 0x96  # 100%
            if strength >= 0.46:
                return 0x95  # 90%
            if strength > 0.0:
                return 0x94  # 75%
            return 0x93      # 60%
        return tuple((level(v), i, colors[i]) for i, v in enumerate(strengths))
