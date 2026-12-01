# Performance view

Run `pad studio` to start the local simulator and open the printed URL in a browser. Pass the same show file used with `pad simulate` to load its routing and effect settings. Use `--port` to change the listening port. The embedded client runs without Node or a separate asset server.

Tap a pad or focus it and press Enter. Each tap sends a press and release at the selected velocity. The Rust runtime computes the displayed colors and keeps advancing when the browser closes. Ctrl+C stops the process. This view uses a simulated MIDI destination.

## Simulator HTTP API v1

| Request | Result |
| --- | --- |
| `GET /api/v1/state` | JSON with `version`, `mode`, `width`, `height`, `hits`, `held_notes`, and `pixels`. Pixels are six-digit hex RGB strings in row-major order from the top left. |
| `POST /api/v1/pads/{pad}/tap/{velocity}` | Triggers one tap and returns `{"ok":true}`. Pads range from 0 to 63, with 0 at the bottom left; velocity ranges from 1 to 127. |

The server binds to IPv4 loopback. Use the printed address or localhost on the selected port. A tap requires an HTTP Origin matching the Host, including its port. Both endpoints accept empty request bodies. The server limits requests to 240 per second across clients. Error responses include a status code and a JSON `error` message.
