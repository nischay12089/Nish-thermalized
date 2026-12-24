//! ColorOS thermal-client IPC server.
//!
//! `libthermalclient.so` (loaded by the camera provider, the perf HAL and the ColorOS urcc service)
//! talks to the thermal engine over four init-created UNIX sockets. The stock `thermal-engine-v2`
//! owns them (`thermal_server.c`); without a server every client connect fails. This module serves
//! the same wire protocol: fixed 0x3ce0-byte frames, the same client table and the same replies.
//!
//! * `thermal-send-client`: event listeners. On connect they receive the current `camera` and
//!   `camcorder` level (always 0: the device's `thermal-engine.conf` carries no camera rules).
//! * `thermal-recv-client`: one request per connection (`override`, `config_query`, `config_set`).
//! * `thermal-recv-passive-client`: `spkr` and the persistent bandwidth clients (`camera_bw`,
//!   `camera_bw_0..15`, `display_bw`); a bandwidth client resets to 0 when it disconnects.
//! * `thermal-send-rule` and the abstract `THERMALE_UI`: log/rule subscribers, held open (nothing is pushed).

use std::collections::{HashMap, HashSet};
use std::io::{self, Read, Write};
use std::sync::Mutex;

/// `sizeof(struct thermal_msg_data)`.
pub const FRAME_SIZE: usize = 0x3ce0;
const NAME_OFF: usize = 4;
const NAME_LEN: usize = 20;
const DATA_OFF: usize = 0x18;
/// `msg_type` of config header and EOF frames (`ALGO_IDX_MAX`).
const CONFIG_FRAME: i32 = 8;
const MAX_CONFIG_SET: i32 = 128;
const BW_LIMIT_BIT: i32 = 0x8000;
const MAX_CAMERA_BW_INSTANCE: i32 = 15;

/// The two sockets that carry requests; the others only push events or hold subscribers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sock {
    Recv,
    Passive,
}

#[derive(PartialEq, Eq, Debug)]
pub enum Client {
    Spkr,
    Override,
    ConfigQuery,
    ConfigSet,
    Bandwidth,
}

/// The `recv_clients[]` table: which client name is accepted on which socket.
pub fn classify(sock: Sock, name: &str) -> Option<Client> {
    match (sock, name) {
        (Sock::Passive, "spkr") => Some(Client::Spkr),
        (Sock::Recv, "override") => Some(Client::Override),
        (Sock::Recv, "config_query") => Some(Client::ConfigQuery),
        (Sock::Recv, "config_set") => Some(Client::ConfigSet),
        (Sock::Passive, "camera_bw" | "display_bw") => Some(Client::Bandwidth),
        (Sock::Passive, n) => {
            // `sscanf("camera_bw_%d")` semantics: leading digits after the prefix.
            let digits: String = n.strip_prefix("camera_bw_")?.chars().take_while(char::is_ascii_digit).collect();
            let inst: i32 = digits.parse().ok()?;
            (inst <= MAX_CAMERA_BW_INSTANCE).then_some(Client::Bandwidth)
        }
        _ => None,
    }
}

/// One protocol frame: `msg_type` at +0, NUL-terminated client name at +4, `req_data` at +0x18.
pub struct Frame(Vec<u8>);

impl Frame {
    pub fn new(msg_type: i32, name: &str, req_data: i32) -> Self {
        let mut b = vec![0u8; FRAME_SIZE];
        b[..4].copy_from_slice(&msg_type.to_le_bytes());
        let n = name.len().min(NAME_LEN - 1);
        b[NAME_OFF..NAME_OFF + n].copy_from_slice(&name.as_bytes()[..n]);
        b[DATA_OFF..DATA_OFF + 4].copy_from_slice(&req_data.to_le_bytes());
        Frame(b)
    }

    pub fn read_from(r: &mut impl Read) -> io::Result<Self> {
        let mut b = vec![0u8; FRAME_SIZE];
        r.read_exact(&mut b)?;
        b[NAME_OFF + NAME_LEN - 1] = 0; // the server forces the last name byte to NUL
        Ok(Frame(b))
    }

    pub fn write_to(&self, w: &mut impl Write) -> io::Result<()> {
        w.write_all(&self.0)
    }

    pub fn msg_type(&self) -> i32 {
        i32::from_le_bytes(self.0[..4].try_into().unwrap())
    }

    pub fn req_data(&self) -> i32 {
        i32::from_le_bytes(self.0[DATA_OFF..DATA_OFF + 4].try_into().unwrap())
    }

    pub fn name(&self) -> String {
        let raw = &self.0[NAME_OFF..NAME_OFF + NAME_LEN];
        let end = raw.iter().position(|&c| c == 0).unwrap_or(NAME_LEN);
        String::from_utf8_lossy(&raw[..end]).into_owned()
    }
}

/// Shared server state: last bandwidth request per client and who is currently connected.
#[derive(Default)]
pub struct ClientServer {
    bandwidth: Mutex<HashMap<String, i32>>,
    connected: Mutex<HashSet<String>>,
    listeners: Mutex<usize>,
}

pub enum Outcome {
    Done,
    /// A bandwidth client stays connected and keeps sending requests.
    Persistent(String),
}

impl ClientServer {
    pub fn status_line(&self) -> String {
        let bw = self.bandwidth.lock().map(|m| {
            let mut v: Vec<_> = m.iter().map(|(k, v)| format!("{k}={v}")).collect();
            v.sort();
            v.join(" ")
        });
        format!(
            "ColorOS clients: event listeners {} | bandwidth {}",
            self.listeners.lock().map(|n| *n).unwrap_or(0),
            bw.unwrap_or_default()
        )
    }

    /// `thermal_recv_data_from_client` for one accepted connection.
    pub fn serve_request<S: Read + Write>(&self, s: &mut S, sock: Sock) -> io::Result<Outcome> {
        let frame = Frame::read_from(s)?;
        let name = frame.name();
        let client = classify(sock, &name).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "unsupported thermal client"))?;
        match client {
            Client::ConfigQuery => {
                // Header carries the total config count (none: the engine has no v2 algorithms), then EOF.
                Frame::new(CONFIG_FRAME, "config_query", 0).write_to(s)?;
                Frame::new(CONFIG_FRAME, "config_query", 0).write_to(s)?;
                Ok(Outcome::Done)
            }
            Client::ConfigSet => {
                self.consume_config_set(s, &frame)?;
                Ok(Outcome::Done)
            }
            Client::Bandwidth => {
                self.record_bandwidth(&name, frame.req_data())?;
                Ok(Outcome::Persistent(name))
            }
            Client::Spkr | Client::Override => Ok(Outcome::Done),
        }
    }

    /// `thermal_config_update_recv`: validates the framing of a config update, nothing consumes it.
    fn consume_config_set<S: Read>(&self, s: &mut S, header: &Frame) -> io::Result<()> {
        let count = header.req_data();
        if header.msg_type() != CONFIG_FRAME || count <= 0 || count > MAX_CONFIG_SET {
            return Ok(());
        }
        for _ in 0..=count {
            let f = Frame::read_from(s)?;
            if f.msg_type() == CONFIG_FRAME && f.req_data() == 0 {
                return Ok(());
            }
            if f.name() != "config_set" {
                return Ok(());
            }
        }
        Ok(())
    }

    fn record_bandwidth(&self, name: &str, value: i32) -> io::Result<()> {
        if value < 0 || value & BW_LIMIT_BIT != 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "bandwidth request out of range"));
        }
        if let Ok(mut m) = self.bandwidth.lock() {
            m.insert(name.to_string(), value);
        }
        Ok(())
    }

    /// Claims a bandwidth client name; a second concurrent connection is refused.
    #[cfg(any(unix, test))]
    fn claim(&self, name: &str) -> bool {
        self.connected.lock().map(|mut c| c.insert(name.to_string())).unwrap_or(false)
    }

    /// Frames after the first one on a persistent bandwidth connection, then the disconnect default.
    pub fn bandwidth_session<S: Read>(&self, s: &mut S, name: &str) {
        while let Ok(f) = Frame::read_from(s) {
            if f.name() != name || self.record_bandwidth(name, f.req_data()).is_err() {
                break;
            }
        }
        if let Ok(mut m) = self.bandwidth.lock() {
            m.insert(name.to_string(), 0);
        }
        if let Ok(mut c) = self.connected.lock() {
            c.remove(name);
        }
    }
}

#[cfg(unix)]
mod unix_server {
    use super::*;
    use std::os::fd::FromRawFd;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::Arc;
    use std::thread;

    const MAX_LISTENERS: usize = 20;
    const MAX_LOG_LISTENERS: usize = 3;
    /// Clients that get their current level the moment they connect to `thermal-send-client`.
    const NOTIFY_ON_CONNECT: [&str; 2] = ["camera", "camcorder"];

    extern "C" {
        fn listen(fd: i32, backlog: i32) -> i32;
    }

    /// `android_get_control_socket`: init publishes the fd as `ANDROID_SOCKET_<name>` with `-` turned into `_`.
    /// Without init's socket the server binds the path itself, like `thermal_server_init`.
    fn listener(name: &str, mode: u32) -> io::Result<UnixListener> {
        let key = format!("ANDROID_SOCKET_{}", name.replace('-', "_"));
        if let Some(fd) = std::env::var(&key).ok().and_then(|v| v.parse::<i32>().ok()) {
            // init binds the socket but leaves listen() to the service (`thermal_server_init` backlog).
            // SAFETY: init handed this descriptor to the process and nothing else owns it.
            if unsafe { listen(fd, MAX_LISTENERS as i32) } != 0 {
                return Err(io::Error::last_os_error());
            }
            // SAFETY: as above.
            return Ok(unsafe { UnixListener::from_raw_fd(fd) });
        }
        let path = format!("/dev/socket/{name}");
        let _ = std::fs::remove_file(&path);
        let l = UnixListener::bind(&path)?;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode))?;
        Ok(l)
    }

    pub fn start(state: Arc<ClientServer>) -> io::Result<()> {
        let send = listener("thermal-send-client", 0o666)?;
        let recv = listener("thermal-recv-client", 0o660)?;
        let passive = listener("thermal-recv-passive-client", 0o666)?;
        let rule = listener("thermal-send-rule", 0o666)?;

        spawn("thermal-send", {
            let st = Arc::clone(&state);
            move || accept_events(send, st)
        });
        spawn("thermal-recv", {
            let st = Arc::clone(&state);
            move || {
                for conn in recv.incoming().flatten() {
                    let mut c = conn;
                    let _ = st.serve_request(&mut c, Sock::Recv);
                }
            }
        });
        spawn("thermal-passive", {
            let st = Arc::clone(&state);
            move || {
                for conn in passive.incoming().flatten() {
                    let st = Arc::clone(&st);
                    thread::spawn(move || serve_passive(conn, st));
                }
            }
        });
        spawn("thermal-rule", move || hold_subscribers(rule));
        #[cfg(target_os = "android")]
        {
            use std::os::android::net::SocketAddrExt;
            use std::os::unix::net::SocketAddr;
            let addr = SocketAddr::from_abstract_name(b"THERMALE_UI")?;
            let ui = UnixListener::bind_addr(&addr)?;
            spawn("thermal-ui", move || hold_subscribers(ui));
        }
        Ok(())
    }

    fn spawn(name: &str, f: impl FnOnce() + Send + 'static) {
        let _ = thread::Builder::new().name(name.to_string()).spawn(f);
    }

    /// Event listeners get the camera and camcorder level on connect; dead ones are dropped on the next accept.
    fn accept_events(l: UnixListener, st: Arc<ClientServer>) {
        let mut live: Vec<UnixStream> = Vec::new();
        for conn in l.incoming().flatten() {
            live.retain(|s| {
                let _ = s.set_nonblocking(true);
                matches!((&*s).read(&mut [0u8; 1]), Err(e) if e.kind() == io::ErrorKind::WouldBlock)
            });
            if live.len() >= MAX_LISTENERS {
                continue;
            }
            let mut c = conn;
            let sent = NOTIFY_ON_CONNECT.iter().try_for_each(|n| Frame::new(0, n, 0).write_to(&mut c));
            if sent.is_ok() {
                live.push(c);
            }
            if let Ok(mut n) = st.listeners.lock() {
                *n = live.len();
            }
        }
    }

    fn serve_passive(mut conn: UnixStream, st: Arc<ClientServer>) {
        if let Ok(Outcome::Persistent(name)) = st.serve_request(&mut conn, Sock::Passive) {
            if st.claim(&name) {
                st.bandwidth_session(&mut conn, &name);
            }
        }
    }

    /// Log and rule subscribers only need their connection kept open.
    fn hold_subscribers(l: UnixListener) {
        let mut held: Vec<UnixStream> = Vec::new();
        for conn in l.incoming().flatten() {
            held.retain(|s| {
                let _ = s.set_nonblocking(true);
                matches!((&*s).read(&mut [0u8; 1]), Err(e) if e.kind() == io::ErrorKind::WouldBlock)
            });
            if held.len() < MAX_LOG_LISTENERS {
                held.push(conn);
            }
        }
    }
}

/// Starts the listener threads. Fails when a socket can neither be inherited nor bound.
#[cfg(unix)]
pub use unix_server::start;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// In-memory stand-in for a connected socket.
    struct Duplex {
        input: Cursor<Vec<u8>>,
        output: Vec<u8>,
    }
    impl Read for Duplex {
        fn read(&mut self, b: &mut [u8]) -> io::Result<usize> {
            self.input.read(b)
        }
    }
    impl Write for Duplex {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.output.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    fn duplex(frames: &[Frame]) -> Duplex {
        let mut v = Vec::new();
        frames.iter().for_each(|f| f.write_to(&mut v).unwrap());
        Duplex { input: Cursor::new(v), output: Vec::new() }
    }

    #[test]
    fn frame_layout_matches_the_wire_format() {
        assert_eq!(FRAME_SIZE, 15584);
        let f = Frame::new(8, "config_query", 5);
        assert_eq!((f.msg_type(), f.name().as_str(), f.req_data()), (8, "config_query", 5));
        let mut raw = Vec::new();
        f.write_to(&mut raw).unwrap();
        assert_eq!(raw.len(), FRAME_SIZE);
        assert_eq!(&raw[4..16], b"config_query");
        assert_eq!(&raw[0x18..0x1c], &5i32.to_le_bytes());
        let long = Frame::new(0, "aaaaaaaaaaaaaaaaaaaaaaaa", 0);
        assert_eq!(long.name().len(), NAME_LEN - 1);
    }

    #[test]
    fn client_table_is_per_socket() {
        assert_eq!(classify(Sock::Recv, "override"), Some(Client::Override));
        assert_eq!(classify(Sock::Passive, "override"), None);
        assert_eq!(classify(Sock::Passive, "camera_bw_15"), Some(Client::Bandwidth));
        assert_eq!(classify(Sock::Passive, "camera_bw_16"), None);
        assert_eq!(classify(Sock::Passive, "display_bw"), Some(Client::Bandwidth));
        assert_eq!(classify(Sock::Passive, "spkr"), Some(Client::Spkr));
    }

    #[test]
    fn config_query_replies_with_header_then_eof() {
        let st = ClientServer::default();
        let mut s = duplex(&[Frame::new(0, "config_query", 0)]);
        st.serve_request(&mut s, Sock::Recv).unwrap();
        assert_eq!(s.output.len(), 2 * FRAME_SIZE);
        let hdr = Frame::read_from(&mut Cursor::new(s.output[..FRAME_SIZE].to_vec())).unwrap();
        assert_eq!((hdr.msg_type(), hdr.req_data()), (CONFIG_FRAME, 0));
    }

    #[test]
    fn bandwidth_values_are_validated_and_reset_on_disconnect() {
        let st = ClientServer::default();
        let mut bad = duplex(&[Frame::new(0, "display_bw", 0x8000)]);
        assert!(st.serve_request(&mut bad, Sock::Passive).is_err());
        let mut ok = duplex(&[Frame::new(0, "display_bw", 100), Frame::new(0, "display_bw", 200)]);
        let Outcome::Persistent(name) = st.serve_request(&mut ok, Sock::Passive).unwrap() else { panic!() };
        assert!(st.claim(&name) && !st.claim(&name));
        st.bandwidth_session(&mut ok.input, &name);
        assert_eq!(st.bandwidth.lock().unwrap()["display_bw"], 0);
        assert!(st.claim(&name));
    }

    #[test]
    fn config_set_consumes_its_frames() {
        let st = ClientServer::default();
        let mut s = duplex(&[
            Frame::new(CONFIG_FRAME, "config_set", 1),
            Frame::new(0, "config_set", 0),
            Frame::new(CONFIG_FRAME, "config_set", 0),
        ]);
        st.serve_request(&mut s, Sock::Recv).unwrap();
        assert_eq!(s.input.position() as usize, 3 * FRAME_SIZE);
        assert!(s.output.is_empty());
    }
}
