"""Musical output for the Flower surface. Assign only IAC Driver (PAD OS)."""

import logging

from _Framework.ControlSurface import ControlSurface


class FlowerIac(ControlSurface):
    flower_iac_protocol = 1

    def __init__(self, c_instance):
        self.flower_iac_online = False
        self._held_notes = set()
        super().__init__(c_instance)
        self.flower_iac_online = True

    def suggest_output_port(self):
        return 'IAC Driver (PAD OS)'

    def flower_note(self, note, velocity):
        if not self.flower_iac_online:
            raise RuntimeError('Flower IAC is disconnected')
        if type(note) is not int or not 36 <= note <= 99:
            raise ValueError('Flower note must be between 36 and 99')
        if type(velocity) is not int or not 0 <= velocity <= 127:
            raise ValueError('Flower velocity must be between 0 and 127')
        # This is the companion surface's output, never the primary APC64 output.
        # Call Live directly so a rapid press and release never get coalesced.
        self._c_instance.send_midi((0x90 if velocity else 0x80, note, velocity))
        if velocity:
            self._held_notes.add(note)
        else:
            self._held_notes.discard(note)

    def disconnect(self):
        try:
            for note in tuple(self._held_notes):
                try:
                    self.flower_note(note, 0)
                except Exception:
                    logging.getLogger(__name__).exception('Flower IAC could not release note %s', note)
        finally:
            self.flower_iac_online = False
            self._held_notes.clear()
            super().disconnect()


def create_instance(c_instance):
    return FlowerIac(c_instance)
