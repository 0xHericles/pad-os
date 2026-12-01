"""Strict whitelist bridge: only physical pad notes can enter Ableton."""
from __future__ import annotations
from .protocol import parse_pad_message


class NoteBridge:
    def __init__(self, send_note, base_note: int = 36, channel: int = 1, raw: bool = False):
        if not 0 <= base_note <= 64:
            raise ValueError('base_note must be 0..64 so +63 <= 127')
        if not 1 <= channel <= 16:
            raise ValueError('channel must be 1..16')
        self.send_note = send_note  # callback(pressed, note, velocity, channel_zero_based)
        self.base_note, self.channel, self.raw = base_note, channel, raw
        self.held: dict[int, tuple[int, int]] = {}

    def receive(self, msg, engine, now=None) -> bool:
        pad = parse_pad_message(msg)
        if pad is None:
            return False
        out_note = pad.pad if self.raw else self.base_note + pad.pad
        out_channel = 6 if self.raw else self.channel - 1
        if pad.pressed:
            # Ensure duplicate note_on does not leave hanging notes.
            if pad.pad in self.held:
                old_note, old_ch = self.held[pad.pad]
                self.send_note(False, old_note, 0, old_ch)
            self.send_note(True, out_note, pad.velocity, out_channel)
            self.held[pad.pad] = (out_note, out_channel)
            engine.trigger(pad.pad, pad.velocity, now)
        else:
            old = self.held.pop(pad.pad, None)
            if old:
                self.send_note(False, old[0], 0, old[1])
        return True

    def all_notes_off(self) -> None:
        for note, ch in self.held.values():
            self.send_note(False, note, 0, ch)
        self.held.clear()
