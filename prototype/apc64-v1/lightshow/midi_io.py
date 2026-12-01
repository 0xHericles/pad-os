"""Exclusive-owner *policy* MIDI session for one APC64 DAW port.

No hardware probing happens in simulator mode. The script refuses to start the
physical light show without an APC64 identity response. Ableton's stock APC64
Control Surface MUST be set to None while using this standalone bridge.
"""
from __future__ import annotations
import logging
import os
from queue import SimpleQueue, Empty
from time import monotonic, sleep

from .bridge import NoteBridge
from .protocol import akai_command, identity_request, parse_identity, parse_view, parse_pad_message, led_message, KNOWN_FIRMWARE

LOG = logging.getLogger(__name__)


def list_midi_ports() -> str:
    import mido
    inputs = '\n'.join('  IN  ' + n for n in mido.get_input_names()) or '  (none)'
    outputs = '\n'.join('  OUT ' + n for n in mido.get_output_names()) or '  (none)'
    return inputs + '\n' + outputs


def _validate_daw_name(port: str):
    n = port.lower()
    if 'apc64' not in n and 'apc 64' not in n:
        raise ValueError('Physical port name must explicitly identify APC64')
    # The unit has four ports. Only its DAW port is valid for LED frames.
    if any(word in n for word in ('custom', 'notes', '(port 2)', '(port 3)', '(port 4)', 'midiin2', 'midiin3', 'midiin4', 'midiout2', 'midiout3', 'midiout4')):
        raise ValueError('Select the APC64 DAW / first USB MIDI port, not Notes/MIDI/Custom')


class APC64Hardware:
    def __init__(self, *, in_port: str, out_port: str, midi_to: str,
                 base_note: int = 36, note_channel: int = 1, raw_notes: bool = False,
                 allow_unknown_firmware: bool = False):
        _validate_daw_name(in_port)
        _validate_daw_name(out_port)
        if not midi_to:
            raise ValueError('Explicit MIDI destination required')
        if midi_to != 'virtual' and 'apc64' in midi_to.lower():
            raise ValueError('Do not route notes back into an APC64 hardware port')
        self.in_port_name, self.out_port_name = in_port, out_port
        self.midi_to = midi_to
        self.allow_unknown_firmware = allow_unknown_firmware
        self.input = self.output = self.notes = None
        self.mido = None
        self.ready = False
        self.session_view = True
        self.firmware = None
        self.queue = SimpleQueue()
        self.last_led: dict[int, tuple[int, int]] = {}
        self.bridge = NoteBridge(self._send_note, base_note=base_note,
                                 channel=note_channel, raw=raw_notes)

    def _receive(self, msg):
        # Ignore MIDI clock, faders, transport and aftertouch at the source.
        if msg.type == "sysex" or parse_pad_message(msg) is not None:
            self.queue.put(msg)

    def _send_sysex(self, data):
        self.output.send(self.mido.Message('sysex', data=tuple(data)))

    def _send_note(self, pressed: bool, note: int, velocity: int, channel: int):
        # Sound only: never direct pad LEDs, SysEx, pitch bends or transport to Live.
        if self.notes is not None:
            self.notes.send(self.mido.Message('note_on' if pressed else 'note_off',
                                              note=note, velocity=velocity, channel=channel))

    def connect(self):
        import mido  # optional, only needed for real hardware
        self.mido = mido
        in_names, out_names = mido.get_input_names(), mido.get_output_names()
        if self.in_port_name not in in_names:
            raise RuntimeError(f'Input not found: {self.in_port_name!r}\n{list_midi_ports()}')
        if self.out_port_name not in out_names:
            raise RuntimeError(f'Output not found: {self.out_port_name!r}\n{list_midi_ports()}')
        if self.midi_to != 'virtual' and self.midi_to not in out_names:
            raise RuntimeError(f'MIDI routing destination not found: {self.midi_to!r}\n{list_midi_ports()}')
        if self.midi_to == 'virtual' and os.name == 'nt':
            raise RuntimeError('Windows: create a loopMIDI port, then set --midi-to to its exact name')
        try:
            if self.midi_to == 'virtual':
                self.notes = mido.open_output('APC64 Lightshow to Live', virtual=True)
            else:
                self.notes = mido.open_output(self.midi_to)
            self.output = mido.open_output(self.out_port_name)
            self.input = mido.open_input(self.in_port_name, callback=self._receive)
            # APC64-specific handshake; no firmware/project memory changes.
            self._send_sysex(akai_command(0x1B, (0,)))  # drum flag off
            self._send_sysex(akai_command(0x19, (0,)))  # Session view
            self._send_sysex(identity_request())
            deadline = monotonic() + 2.5
            while monotonic() < deadline:
                try:
                    message = self.queue.get_nowait()
                except Empty:
                    sleep(.015)
                    continue
                fw = parse_identity(message)
                if fw:
                    self.firmware = fw
                    break
            if not self.firmware:
                raise RuntimeError('No verified APC64 MIDI identity reply. Not entering DAW mode.')
            if self.firmware != KNOWN_FIRMWARE and not self.allow_unknown_firmware:
                raise RuntimeError(
                    'Firmware %s not validated against 1.2.1.6. ' % '.'.join(map(str, self.firmware)) +
                    'Use --allow-unknown-firmware only after verifying compatible MIDI behavior.')
            if self.firmware != KNOWN_FIRMWARE:
                LOG.warning('Firmware %s differs from observed 1.2.1.6; behavior unverified', self.firmware)
            self._send_sysex(akai_command(0x1C, (1,)))  # enter DAW mode
            self.ready = True
            self._send_sysex(akai_command(0x19, (0,)))  # select Session view
            self.last_led.clear()
            LOG.info('APC64 firmware %s; DAW grid active', '.'.join(map(str,self.firmware)))
            LOG.info('Sound MIDI destination: %s', getattr(self.notes,'name',self.midi_to))
        except BaseException:
            self.close()
            raise

    def poll(self, engine):
        if not self.ready:
            return
        for _ in range(256):
            try:
                msg = self.queue.get_nowait()
            except Empty:
                break
            mode = parse_view(msg)
            if mode is not None:
                if mode != 0:
                    self.bridge.all_notes_off()
                    self.session_view = False
                else:
                    self.session_view = True
                    self.last_led.clear()  # pad mode changed; repaint
                continue
            if self.session_view:
                self.bridge.receive(msg, engine)

    def paint(self, frame):
        if not self.ready or not self.session_view:
            return
        for pad, led in enumerate(frame):
            state = (led.color, led.behavior) if led.color else (0, 0)
            if self.last_led.get(pad) == state:
                continue
            raw = led_message(pad, *state)
            self.output.send(self.mido.Message.from_bytes(raw))
            self.last_led[pad] = state

    def close(self):
        try:
            self.bridge.all_notes_off()
        except Exception:
            LOG.exception('Could not release held notes')
        if self.output is not None and self.mido is not None:
            try:
                if self.ready:
                    for pad in range(64):
                        self.output.send(self.mido.Message.from_bytes(led_message(pad, 0)))
                    self._send_sysex(akai_command(0x1C, (0,)))
            except Exception:
                LOG.warning('Could not clear/exit DAW mode; reconnect USB to reset', exc_info=True)
        self.ready = False
        for field in ('input','output','notes'):
            port = getattr(self, field)
            if port is not None:
                try:
                    port.close()
                except Exception:
                    LOG.warning('Could not close %s',field)
                setattr(self,field,None)
