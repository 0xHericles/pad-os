"""Locate the one live Flower IAC surface and send musical notes through it."""

from _Framework.ControlSurface import get_control_surfaces


def _receivers():
    return [surface for surface in get_control_surfaces()
            if getattr(surface, 'flower_iac_protocol', None) == 1
            and getattr(surface, 'flower_iac_online', False)]


class IacOutput:
    def __init__(self):
        receivers = _receivers()
        if len(receivers) != 1:
            raise RuntimeError('Select exactly one Flower IAC surface with output IAC Driver (PAD OS)')
        self._receiver = receivers[0]
        self._held = set()

    @property
    def online(self):
        if self._receiver is None:
            return False
        receivers = _receivers()
        return len(receivers) == 1 and receivers[0] is self._receiver

    def send(self, note, velocity):
        if not self.online:
            raise RuntimeError('Flower IAC output is unavailable')
        self._receiver.flower_note(note, velocity)
        if velocity:
            self._held.add(note)
        else:
            self._held.discard(note)

    def close(self):
        receiver, self._receiver = self._receiver, None
        if receiver is None:
            return
        failure = None
        try:
            if receiver.flower_iac_online:
                for note in tuple(self._held):
                    try:
                        receiver.flower_note(note, 0)
                    except Exception as error:
                        failure = error
        finally:
            self._held.clear()
        if failure is not None:
            raise failure
