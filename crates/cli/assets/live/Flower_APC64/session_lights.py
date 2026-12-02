"""Session LED choreography for Flower. Pad 0 is the lower-left pad."""
from math import atan2, cos, hypot, isfinite, pi, sin

CYAN, MAGENTA, VIOLET, PEACH, GOLD, ORANGE = 33, 53, 49, 8, 61, 9
SESSION_GREEN = 21
BRIGHTNESS = (0x93, 0x94, 0x95, 0x96)
POINTS = tuple((x, y, hypot(x - 3.5, y - 3.5), atan2(y - 3.5, x - 3.5))
               for y in range(8) for x in range(8))

# Durations here only supply a fallback for previewing a normalized playhead.
# Live supplies the actual elapsed beats as well as the normalized clip position.
CUES = {
    'A1': ('arp', 0, CYAN, VIOLET, 1),
    'A2': ('arp', 1, CYAN, MAGENTA, 7),
    'B1': ('bloom', 0, PEACH, MAGENTA, 16),
    'B2': ('bloom', 1, VIOLET, PEACH, 16),
    'B3': ('bloom', 2, MAGENTA, GOLD, 16),
    'B4': ('bloom', 3, GOLD, MAGENTA, 24),
    'R1': ('riff', 0, VIOLET, CYAN, 1.5),
    'R2': ('riff', 1, CYAN, VIOLET, 2.5),
    'R3': ('riff', 2, MAGENTA, CYAN, 2),
    'R4': ('riff', 3, PEACH, VIOLET, 2),
    'V': ('storm', 0, ORANGE, GOLD, 20),
    'Ref': ('intro', 0, MAGENTA, CYAN, 72),
    'Ensaio': ('turn', 0, CYAN, ORANGE, 12),
}


def ridge(delta, half_width):
    return max(0., 1. - abs(delta) / half_width)


def cue_frame(family, variant, phase, beats):
    """Yield (pad, strength, accent). None strength cuts a black shape into the backdrop."""
    if family == 'intro':
        # The full intro opens as a flower, picks up the arp, then swirls away.
        if phase < .34:
            family, phase = 'bloom', phase / .34
        elif phase < .7:
            family, variant, phase = 'arp', 1, (phase - .34) / .36
        else:
            family, phase = 'storm', (phase - .7) / .3
    elif family == 'turn':
        if phase < .50:
            family, variant, phase = 'riff', 2, phase * 2
        else:
            family, phase = 'storm', (phase - .5) * 2

    # No wall clock: stopping, changing tempo and looping the clip all move its light.
    pulse = .5 + .5 * cos(2 * pi * beats)
    sweep = phase if family == 'arp' and variant == 0 else (beats / 2.) % 1.
    bloom_size = 1. + 3.4 * (.5 - .5 * cos(2 * pi * beats / 4.)) + .75 * phase
    petal_rotation = (variant + phase) * pi / 8.
    riff_phase = 1. - phase if variant in (1, 3) else phase
    head = riff_phase * 8.
    storm_spin = 2. * pi * beats / 4.
    for pad, (x, y, radius, angle) in enumerate(POINTS):
        if family == 'arp':
            # Two rising staircases wrap across the grid; the bright step leads the echo.
            offset = (y - x - 8. * sweep + 4.) % 8. - 4.
            lead = ridge(offset, 1.12)
            echo = .62 * ridge(offset + 2.7, .94)
            strength, accent = max(lead, echo), echo > lead
            # Leave a black stripe alongside the leading staircase.
            shadow = .65 <= offset <= 2.75
        elif family == 'bloom':
            # Four petal tips open out from the middle; the inner rim reads on dark pads.
            petal = .45 + .55 * cos(2. * (angle - petal_rotation)) ** 2
            rim = ridge(radius - bloom_size * petal, 1.18)
            inner = .60 * ridge(radius - .54 * bloom_size * petal, .88)
            strength, accent = max(rim, inner), inner > rim or petal > .94
            # Trace the outer edge of the opening petals in black.
            shadow = .75 <= radius - bloom_size * petal <= 2.25
        elif family == 'riff':
            center = 3.5 + 2.75 * sin((x / 7. + riff_phase) * pi + variant * pi / 2.)
            # A guitar phrase sweeps left-to-right; its answer sweeps right-to-left.
            ribbon = ridge(y - center, 1.35)
            crest = ridge(x - head, 2.7)
            strength, accent = ribbon * (.48 + .52 * crest), crest > .54
            if variant >= 2:
                echo = .65 * ridge(y - (7. - center), 1.25)
                if echo > strength:
                    strength, accent = echo, False
            # A dark ribbon trails the curve toward the middle of the grid.
            inside = (y - center) if center < 3.5 else (center - y)
            shadow = .75 <= inside <= 2.75
        else:
            # Two spiral arms turn in beat time. The closing impact expands to the corners.
            arms = .5 + .5 * cos(2. * angle - 1.15 * radius - storm_spin)
            spiral = arms ** 4 * (.75 + .25 * pulse)
            shock = 0.
            if phase >= .72:
                shock = ridge(radius - 6. * (phase - .72) / .28, 1.18)
            strength, accent = max(spiral, shock), shock > spiral or radius < 1.65
            # The rotating gaps between the spiral arms reveal the spin.
            shadow = arms < .18
        if strength >= .26:
            yield pad, strength, accent
        elif shadow:
            yield pad, None, False


def source_color(pad, native_leds):
    stock = native_leds.get(pad)
    if stock and len(stock) == 3:
        status, address, color = stock
        if status & 0xF0 == 0x90 and address == pad and 0 < color < 128:
            return color
    return SESSION_GREEN


def session_highlights(clips, native_leds, protected=()):
    """Compose sparse overlays; callers restore departing cells from the native cache.

    Clips contain (pad, normalized progress, clip name, elapsed beats, visible).
    An off-screen clip paints its figure but has no launch-pad marker.
    """
    protected = set(protected)
    pixels = {}
    shadows = set()
    markers = {}
    for item in clips:
        if len(item) < 3:
            continue
        origin, progress, name = item[:3]
        if type(origin) is not int or not 0 <= origin < 64 or not isfinite(progress):
            continue
        cue_name = name.partition(' · ')[0]
        cue = CUES.get(cue_name)
        if cue is None:
            continue
        phase = min(1., max(0., progress))
        family, variant, main, accent, duration = cue
        beats = item[3] if len(item) > 3 else phase * duration
        if not isfinite(beats):
            continue
        for pad, strength, is_accent in cue_frame(family, variant, phase, beats):
            if pad in protected:
                continue
            if strength is None:
                shadows.add(pad)
                continue
            color = accent if is_accent else main
            # The ranking is independent of the order Live reports simultaneous tracks.
            rank = (strength, cue_name, origin)
            if pad not in pixels or rank > pixels[pad][0]:
                level = 3 if strength >= .72 else 2 if strength >= .46 else 1
                pixels[pad] = (rank, (BRIGHTNESS[level], pad, color))
        if (len(item) < 5 or item[4]) and origin not in protected:
            level = BRIGHTNESS[min(3, int(phase * 4))]
            marker = (level, origin, source_color(origin, native_leds))
            markers[origin] = max(markers.get(origin, ()), marker)
    # Palette index zero explicitly turns the pad off. Omitted pads keep their native LED.
    # Paint every clip's light above every shadow, including when two figures cross.
    result = {pad: (0x90, pad, 0) for pad in shadows}
    result.update((pad, pixel[1]) for pad, pixel in pixels.items())
    result.update(markers)
    return result
