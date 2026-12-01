//! Local HTTP interface for a native simulator session. All timing and effects
//! come from the runtime; the browser only sends taps and displays snapshots.
use pad_runtime::{
    apc64, Color, DiscardTransport, PadEvent, Position, RecordingTransport, Session,
};
use serde_json::json;
use std::io;
use std::net::Ipv4Addr;
use std::time::{Duration, Instant};
use tiny_http::{Header, Method, Request, Response, Server};

const INDEX: &str = include_str!("../../../apps/studio/index.html");
const CSS: &str = include_str!("../../../apps/studio/studio.css");
const JS: &str = include_str!("../../../apps/studio/studio.js");
const TICK: Duration = Duration::from_millis(33);

/// Run the simulator until the process stops. A port of zero selects a free port.
pub fn serve(session: Session, port: u16) -> io::Result<()> {
    serve_named(session, "untitled", port)
}

/// Serve a simulator session and expose the loaded show name to clients.
pub fn serve_named(session: Session, show_name: &str, port: u16) -> io::Result<()> {
    let server = Server::http((Ipv4Addr::LOCALHOST, port)).map_err(io::Error::other)?;
    let addr = server.server_addr().to_ip().expect("bound to IPv4");
    println!("Studio listening at http://{addr}/ (simulator only)");
    let mut studio = Studio::new(session, show_name, addr.port());
    let start = Instant::now();
    let mut next_tick = start;
    loop {
        let now = Instant::now();
        if now >= next_tick {
            studio
                .session
                .tick(start.elapsed().as_millis() as u64, &mut DiscardTransport)?;
            next_tick = now + TICK;
        }
        if let Some(request) =
            server.recv_timeout(next_tick.saturating_duration_since(Instant::now()))?
        {
            let reply = studio.handle(&request, start.elapsed().as_millis() as u64);
            // A disconnected browser cannot end the simulator session.
            let _ = request.respond(reply.into_response());
        }
    }
}

struct Studio {
    session: Session,
    show_name: String,
    last_event: Option<serde_json::Value>,
    authorities: [String; 2],
    window_ms: u64,
    requests: u16,
}

impl Studio {
    fn new(session: Session, show_name: &str, port: u16) -> Self {
        // Browsers omit the default port from Host and Origin.
        let suffix = if port == 80 {
            String::new()
        } else {
            format!(":{port}")
        };
        Self {
            session,
            show_name: show_name.to_owned(),
            last_event: None,
            authorities: [format!("127.0.0.1{suffix}"), format!("localhost{suffix}")],
            window_ms: 0,
            requests: 0,
        }
    }

    fn handle(&mut self, request: &Request, now_ms: u64) -> Reply {
        let host = header(request, "Host");
        if !self
            .authorities
            .iter()
            .any(|allowed| Some(allowed.as_str()) == host)
        {
            return Reply::error(403, "Invalid host");
        }
        if request.headers().len() > 64 || request.url().len() > 256 {
            return Reply::error(413, "Request too large");
        }
        if request.body_length().unwrap_or_default() != 0
            || request
                .headers()
                .iter()
                .any(|h| h.field.equiv("Transfer-Encoding"))
        {
            return Reply::error(413, "These endpoints do not accept a request body");
        }
        if now_ms.saturating_sub(self.window_ms) >= 1000 {
            self.window_ms = now_ms;
            self.requests = 0;
        }
        if self.requests >= 240 {
            return Reply::error(429, "Request rate exceeded");
        }
        self.requests += 1;
        match (request.method(), request.url()) {
            (&Method::Get, "/") => Reply::asset("text/html", INDEX),
            (&Method::Get, "/studio.css") => Reply::asset("text/css", CSS),
            (&Method::Get, "/studio.js") => Reply::asset("text/javascript", JS),
            (&Method::Get, "/api/v1/state") => {
                let frame = self.session.frame(now_ms);
                let settings = self.session.settings();
                let pixels: Vec<_> = frame.pixels().iter().copied().map(color_hex).collect();
                Reply::json(
                    200,
                    json!({
                        "version": 1, "mode": "simulator", "status": "running",
                        "width": frame.width(), "height": frame.height(), "pixels": pixels,
                        "hits": self.session.hit_count(), "held_notes": self.session.active_notes(),
                        "show_name": self.show_name,
                        "effect": {"id": "ripple", "color": color_hex(settings.color), "duration_ms": settings.duration_ms},
                        "routing": {"base_note": settings.base_note, "channel": settings.channel},
                        "last_event": self.last_event,
                    }),
                )
            }
            (&Method::Post, path) if path.starts_with("/api/v1/pads/") => {
                // Origin validation keeps unrelated web pages from controlling the runtime.
                if header(request, "Origin").and_then(|o| o.strip_prefix("http://")) != host {
                    return Reply::error(403, "A matching local Origin is required");
                }
                let Some((pad, position, velocity)) = parse_tap(path) else {
                    return Reply::error(400, "Expected /api/v1/pads/{0..63}/tap/{1..127}");
                };
                // Record only this simulated tap's emitted messages; retain just its attack.
                let mut io = RecordingTransport::default();
                let result = self
                    .session
                    .process_pad(PadEvent::Pressed { position, velocity }, now_ms, &mut io)
                    .and_then(|_| {
                        self.session
                            .process_pad(PadEvent::Released { position }, now_ms, &mut io)
                    });
                match result {
                    Ok(()) => {
                        if let Some([status, note, velocity]) = io.notes.first().copied() {
                            if status >> 4 == 9 && velocity > 0 {
                                self.last_event = Some(json!({
                                    "pad": pad, "note": note, "velocity": velocity,
                                    "channel": (status & 15) + 1, "at_ms": now_ms,
                                }));
                            }
                        }
                        Reply::json(200, json!({"ok":true}))
                    }
                    Err(_) => Reply::error(500, "The simulator could not process this tap"),
                }
            }
            _ => Reply::error(404, "Unknown endpoint"),
        }
    }
}

fn header<'a>(request: &'a Request, name: &'static str) -> Option<&'a str> {
    let mut values = request.headers().iter().filter(|h| h.field.equiv(name));
    let first = values.next()?;
    if values.next().is_some() {
        return None;
    }
    Some(first.value.as_str())
}

fn color_hex(color: Color) -> String {
    format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b)
}

fn parse_tap(path: &str) -> Option<(u8, Position, u8)> {
    let (pad, velocity) = path.strip_prefix("/api/v1/pads/")?.split_once("/tap/")?;
    let pad = pad.parse::<u8>().ok()?;
    let position = apc64::position(pad)?;
    let velocity = velocity.parse::<u8>().ok()?;
    (1..=127)
        .contains(&velocity)
        .then_some((pad, position, velocity))
}

struct Reply {
    code: u16,
    mime: &'static str,
    body: Vec<u8>,
}

impl Reply {
    fn asset(mime: &'static str, text: &'static str) -> Self {
        Self {
            code: 200,
            mime,
            body: text.as_bytes().to_vec(),
        }
    }
    fn json(code: u16, value: serde_json::Value) -> Self {
        Self {
            code,
            mime: "application/json",
            body: value.to_string().into_bytes(),
        }
    }
    fn error(code: u16, message: &str) -> Self {
        Self::json(code, json!({"error":message}))
    }
    fn into_response(self) -> Response<std::io::Cursor<Vec<u8>>> {
        let mut response = Response::from_data(self.body).with_status_code(self.code);
        for (name,value) in [
            ("Content-Type",self.mime),
            ("Cache-Control","no-store"),
            ("X-Content-Type-Options","nosniff"),
            ("Content-Security-Policy","default-src 'none'; script-src 'self'; connect-src 'self'; style-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'"),
        ] {
            response.add_header(Header::from_bytes(name, value).expect("static HTTP header"));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiny_http::TestRequest;

    fn request(method: Method, path: &str) -> TestRequest {
        TestRequest::new()
            .with_method(method)
            .with_path(path)
            .with_header(Header::from_bytes("Host", "127.0.0.1:8787").unwrap())
    }

    fn origin(value: &str) -> Header {
        Header::from_bytes("Origin", value).unwrap()
    }

    #[test]
    fn tap_runs_the_native_engine_and_releases_the_note() {
        let mut studio = Studio::new(Session::new(), "test", 8787);
        let tap = request(Method::Post, "/api/v1/pads/0/tap/127")
            .with_header(origin("http://127.0.0.1:8787"));
        assert_eq!(studio.handle(&tap.into(), 10).code, 200);
        let reply = studio.handle(&request(Method::Get, "/api/v1/state").into(), 10);
        let state: serde_json::Value = serde_json::from_slice(&reply.body).unwrap();
        assert_eq!(state["hits"], 1);
        assert_eq!(state["held_notes"], 0);
        assert_eq!(state["pixels"].as_array().unwrap().len(), 64);
        assert_ne!(state["pixels"][56], "#000000");
    }

    #[test]
    fn reports_the_loaded_show_and_last_routed_attack() {
        let settings = pad_runtime::Settings {
            base_note: 24,
            channel: 6,
            duration_ms: 450,
            color: Color::new(1, 2, 240),
        };
        let mut studio = Studio::new(Session::with_settings(settings).unwrap(), "night", 8787);
        let state = |studio: &mut Studio| -> serde_json::Value {
            let reply = studio.handle(&request(Method::Get, "/api/v1/state").into(), 500);
            serde_json::from_slice(&reply.body).unwrap()
        };
        let initial = state(&mut studio);
        assert_eq!(initial["mode"], "simulator");
        assert_eq!(initial["status"], "running");
        assert_eq!(initial["show_name"], "night");
        assert_eq!(initial["routing"], json!({"base_note":24,"channel":6}));
        assert_eq!(
            initial["effect"],
            json!({"id":"ripple","color":"#0102f0","duration_ms":450})
        );
        assert!(initial["last_event"].is_null());

        let origin = origin("http://127.0.0.1:8787");
        for (path, time, expected_code) in [
            ("/api/v1/pads/2/tap/12", 501, 200),
            ("/api/v1/pads/43/tap/91", 520, 200),
            ("/api/v1/pads/88/tap/127", 521, 400),
        ] {
            let req = request(Method::Post, path).with_header(origin.clone());
            assert_eq!(studio.handle(&req.into(), time).code, expected_code);
        }
        let result = state(&mut studio);
        assert_eq!(result["hits"], 2);
        assert_eq!(result["held_notes"], 0);
        assert_eq!(
            result["last_event"],
            json!({"pad":43,"note":67,"velocity":91,"channel":6,"at_ms":520})
        );
    }

    #[test]
    fn rejects_foreign_hosts_origins_bodies_and_invalid_taps() {
        let mut studio = Studio::new(Session::new(), "test", 8787);
        let foreign_host =
            TestRequest::new().with_header(Header::from_bytes("Host", "example.com").unwrap());
        let path = "/api/v1/pads/0/tap/127";
        assert_eq!(studio.handle(&foreign_host.into(), 0).code, 403);
        assert_eq!(
            studio.handle(&request(Method::Post, path).into(), 0).code,
            403
        );
        for value in ["null", "http://example.com", "http://127.0.0.1:9000"] {
            let req = request(Method::Post, path).with_header(origin(value));
            assert_eq!(studio.handle(&req.into(), 0).code, 403);
        }
        let req = request(Method::Post, path)
            .with_header(origin("http://127.0.0.1:8787"))
            .with_body("large body");
        assert_eq!(studio.handle(&req.into(), 0).code, 413);
        for path in [
            "/api/v1/pads/64/tap/10",
            "/api/v1/pads/3/tap/0",
            "/api/v1/pads/3/tap/128",
        ] {
            let req = request(Method::Post, path).with_header(origin("http://127.0.0.1:8787"));
            assert_eq!(studio.handle(&req.into(), 0).code, 400);
        }
        assert_eq!(studio.session.hit_count(), 0);
    }

    #[test]
    fn bounded_request_window_resets() {
        let mut studio = Studio::new(Session::new(), "test", 8787);
        let req: Request = request(Method::Get, "/unknown").into();
        for _ in 0..240 {
            assert_eq!(studio.handle(&req, 0).code, 404);
        }
        assert_eq!(studio.handle(&req, 999).code, 429);
        assert_eq!(studio.handle(&req, 1000).code, 404);
    }
}
