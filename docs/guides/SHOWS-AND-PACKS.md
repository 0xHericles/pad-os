# Shows and packs

A show describes one pad performance. Open the [Aurora show](../../packs/starter/aurora.show.json) to edit the routing, ripple color or duration. A pad press starts a wave and produces one musical attack. Holding it sustains the note. Releasing it sends Note Off. Subsequent visual frames only update the LEDs.

| Field | Meaning in version 1 |
| --- | --- |
| `version` | The integer `1`. Unknown versions and fields are rejected. Future incompatible formats need a new version and explicit migration. |
| `name` | A portable identifier of 1–64 lowercase ASCII letters, digits or hyphens. Start with a letter or digit. Windows reserved device names are excluded. |
| `driver` | `akai/apc64` selects the 8×8 mapping. The simulator uses the same mapping as the driver. |
| `routing.base_note` | The outgoing note for grid pad 0. The remaining pads add offsets 1–63. The base can be 0–64. The prototype models pad 0 in the lower left; orientation needs confirmation on hardware. |
| `routing.channel` | The DAW destination's MIDI channel, numbered 1–16. |
| `effect.id` | `ripple` creates a radial wave centered on each newly pressed pad. |
| `effect.color` | Three logical RGB channels, each 0–255. The driver approximates the color with its hardware palette. |
| `effect.duration_ms` | Time from the start to the end of the ripple in milliseconds, from 1 to 60000. |

All fields are required. The Aurora starter uses base note 36, channel 1 and a 650 ms mint-colored wave. Version 1 handles pad-triggered ripples and a static map. Layers, MIDI clock, cues, scenes and hot reload remain on the roadmap.

A [version 1 pack](../../packs/starter/aurora.padpack) is a UTF-8 JSON manifest in a file with the `.padpack` extension. Its `shows` array contains 1–64 complete show definitions with distinct names. The first entry is the default performance. Inline shows make the pack self-contained. Version 1 accepts no file references, scripts, archives or binary assets. Port selection and authorization to use hardware are local runtime decisions.

The standalone file limit is 64 KiB per show and 1 MiB per pack. Loading or validating a manifest only reads the selected file. Installing writes a validated manifest into the selected directory using its validated name. Existing files are preserved and concurrent installs can only publish a complete file. The directory's filesystem must support hard links.

Use the [show schema](../../schemas/show-v1.schema.json) and [pack schema](../../schemas/pack-v1.schema.json) for editor support. Runtime validation also checks the file size, duplicate entries and portable names.
