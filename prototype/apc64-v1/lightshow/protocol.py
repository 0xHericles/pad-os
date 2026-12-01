"""APC64-specific, bounded MIDI wire format. NOT APC mini / Launchpad.

Sources: Live 12 APC64/midi.py, elements.py, colors.py, and observed
APC64 firmware 1.2.1.6 protocol (esazhin/apc64-control).
No EEPROM/project/global write command is implemented here.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Optional

AKAI = 0x47
PRODUCT = 0x53
PAD_INPUT_CHANNEL = 6  # zero-indexed; MIDI channel 7
PAD_COUNT = 64
KNOWN_FIRMWARE = (1, 2, 1, 6)


@dataclass(frozen=True)
class PadInput:
    pad: int
    pressed: bool
    velocity: int


def pad_xy(pad: int) -> tuple[int, int]:
    """x=0..7 left-right, y=0..7 top-bottom; note 0 is bottom-left."""
    if not 0 <= pad < PAD_COUNT:
        raise ValueError(f'APC64 pad index must be 0..63: {pad}')
    return pad % 8, 7 - pad // 8


def xy_pad(x: int, y: int) -> int:
    if not (0 <= x <= 7 and 0 <= y <= 7):
        raise ValueError(f'Grid coordinates must be in 0..7: {(x, y)}')
    return (7 - y) * 8 + x


def parse_pad_message(msg) -> Optional[PadInput]:
    """Accept ONLY APC64 DAW-grid notes, never side buttons or other ports."""
    if msg.type not in ('note_on', 'note_off') or msg.channel != PAD_INPUT_CHANNEL:
        return None
    if not 0 <= msg.note < PAD_COUNT:
        return None
    pressed = msg.type == 'note_on' and msg.velocity > 0
    return PadInput(msg.note, pressed, msg.velocity if pressed else 0)


def akai_command(command: int, payload: tuple[int, ...] = ()) -> tuple[int, ...]:
    """Mido SysEx .data (without framing F0/F7). Only 0x19, 0x1B, 0x1C allowed."""
    if command not in (0x19, 0x1B, 0x1C):
        raise ValueError('Blocked unsafe/unknown APC64 SysEx command')
    if any(not 0 <= n < 128 for n in payload):
        raise ValueError('Invalid 7-bit SysEx payload')
    count = len(payload)
    return (AKAI, 0, PRODUCT, command, (count >> 7) & 127, count & 127, *payload)


def identity_request() -> tuple[int, ...]:
    return (0x7E, 0x7F, 0x06, 0x01)


def parse_identity(msg) -> Optional[tuple[int, int, int, int]]:
    """Strict universal non-realtime identity response for APC64; returns firmware."""
    if msg.type != 'sysex':
        return None
    d = tuple(msg.data)
    # F0 7E <dev> 06 02 47 53 00 19 <fw4> ... F7
    if len(d) < 12 or d[0] != 0x7E or d[2:8] != (0x06, 0x02, 0x47, 0x53, 0x00, 0x19):
        return None
    return tuple(d[8:12])


def parse_view(msg) -> Optional[int]:
    """APC64 0x19 (pad mode) report (0 = Session view)."""
    if msg.type != 'sysex':
        return None
    d = tuple(msg.data)
    if len(d) == 7 and d[:6] == (AKAI, 0, PRODUCT, 0x19, 0, 1):
        return d[6]
    return None


def led_message(pad: int, palette: int, behavior: int = 6) -> tuple[int, int, int]:
    """MIDI bytes: note-on ch=behavior, note=pad, velocity=palette index.

    The APC64 behavior is NOT MIDI velocity brightness. ch 6 = full,
    ch 0 = 10%, ch 10 = native pulse. Off = 0x90, pad, 0.
    """
    pad_xy(pad)
    if not 0 <= palette < 128 or not 0 <= behavior <= 15:
        raise ValueError('Invalid APC64 palette/behavior')
    if palette == 0:
        return (0x90, pad, 0)
    return (0x90 | behavior, pad, palette)
