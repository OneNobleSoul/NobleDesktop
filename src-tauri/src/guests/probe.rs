//! Shows on a real WebView2 that a widget reaches nothing. The same page (`tools/guest-probe`) runs twice: as the
//! app serves it, and as a control without the header `Connection-Allowlist`. Only when the control gets
//! through does the silence of the other one prove anything.

use std::io::Read;
use std::net::{IpAddr, TcpListener, TcpStream, UdpSocket};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use noble_core::guests::Package;
use noble_core::store::new_id;
use tauri::http::header::{CONTENT_SECURITY_POLICY, CONTENT_TYPE};
use tauri::http::{HeaderValue, Response};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

use super::scheme::{answer, serve, slot, ALLOWLIST, SCHEME};
use super::{is_supported, webview};
use crate::state::{lock, AppState};

const CONTROL: &str = "control";
/// Without the last two, Chromium itself may keep pages away from the local network, where we listen.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion,\
LocalNetworkAccessChecks,LocalNetworkAccessChecksWebRTC --disable-backgrounding-occluded-windows";

type Notes = Arc<Mutex<Vec<String>>>;

fn notes(list: &Notes) -> Vec<String> {
    lock(list).clone()
}

/// Notes whatever arrives at one port by TCP or UDP.
struct Listener {
    port: u16,
    tcp: Notes,
    udp: Notes,
}

impl Listener {
    fn new() -> Self {
        // The port is free for TCP, for UDP it may be taken.
        let (streams, packets) = (0..50)
            .find_map(|_| {
                let streams = TcpListener::bind("0.0.0.0:0").ok()?;
                let packets = UdpSocket::bind(("0.0.0.0", streams.local_addr().ok()?.port())).ok()?;
                Some((streams, packets))
            })
            .expect("a free port");
        let port = streams.local_addr().unwrap().port();
        let (tcp, udp) = (Notes::default(), Notes::default());
        let (seen_tcp, seen_udp) = (tcp.clone(), udp.clone());
        std::thread::spawn(move || {
            for mut stream in streams.incoming().flatten() {
                let seen = seen_tcp.clone();
                std::thread::spawn(move || {
                    let mut start = [0; 60];
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
                    let length = stream.read(&mut start).unwrap_or(0);
                    lock(&seen).push(start[..length].escape_ascii().to_string());
                });
            }
        });
        std::thread::spawn(move || {
            let mut packet = [0; 60];
            loop {
                // A packet that is longer is an error in Windows, but it has arrived all the same.
                let length = packets.recv(&mut packet).unwrap_or(0);
                lock(&seen_udp).push(packet[..length].escape_ascii().to_string());
            }
        });
        Self { port, tcp, udp }
    }

    /// It would hear something if there was something.
    fn check(&self, host: IpAddr) {
        drop(TcpStream::connect((host, self.port)).expect("the listener takes TCP"));
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
        socket.send_to(b"test", (host, self.port)).unwrap();
        let heard = || !notes(&self.tcp).is_empty() && !notes(&self.udp).is_empty();
        assert!(wait(Duration::from_secs(5), heard), "the listener is deaf");
        lock(&self.tcp).clear();
        lock(&self.udp).clear();
    }
}

fn wait(most: Duration, done: impl Fn() -> bool) -> bool {
    let start = Instant::now();
    while !done() {
        if start.elapsed() > most {
            return false;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    true
}

/// Address of this PC in its network. Nothing is sent for that.
fn own_address() -> IpAddr {
    let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
    socket.connect("192.0.2.1:9").unwrap();
    socket.local_addr().unwrap().ip()
}

/// A page of ours with the widget in the frame that the desk uses. It also calls a command, to show that
/// commands arrive when they are allowed.
fn desk(query: &str, host: IpAddr) -> Response<Vec<u8>> {
    let (scheme, port) = query.split_once('=').unwrap_or_default();
    let address = format!("http://{scheme}.w0.localhost/noble-probe/index.html#host={host}&port={port}&name={scheme}.noble-probe.invalid");
    let page = format!(
        "<!doctype html><title>desk</title><iframe sandbox='allow-scripts' inert width='300' height='200' src='{address}'></iframe>
         <script>__TAURI_INTERNALS__.invoke('list_guests')</script>"
    );
    let policy = format!(
        "default-src 'self' 'unsafe-inline'; connect-src ipc: http://ipc.localhost; \
         frame-src http://{SCHEME}.w0.localhost http://{CONTROL}.w0.localhost"
    );
    Response::builder()
        .header(CONTENT_TYPE, "text/html")
        .header(CONTENT_SECURITY_POLICY, policy)
        .body(page.into_bytes())
        .unwrap()
}

/// The same answer as in the app, only without the header.
fn without_header(mut response: Response<Vec<u8>>) -> Response<Vec<u8>> {
    let headers = response.headers_mut();
    headers.remove(ALLOWLIST.0);
    if let Some(policy) = headers.get_mut(CONTENT_SECURITY_POLICY) {
        let own = policy
            .to_str()
            .unwrap()
            .replace(&format!("http://{SCHEME}."), &format!("http://{CONTROL}."));
        *policy = HeaderValue::from_str(&own).unwrap();
    }
    response
}

/// What the page reports in the name of a picture it asks for: how much it has tried, and what was not
/// refused.
fn report(asked: &Notes) -> Option<(usize, String)> {
    let asked = notes(asked);
    let (_, result) = asked.iter().find_map(|path| path.split_once("/done-"))?;
    let (tried, reached) = result.strip_suffix(".png")?.split_once('-')?;
    Some((tried.parse().ok()?, reached.to_owned()))
}

#[test]
#[ignore = "opens windows and needs WebView2"]
fn nothing_leaves_a_widget_on_real_windows() {
    println!("WebView2 {}", webview());
    assert!(is_supported(webview(), true), "this WebView2 is too old to show anything");

    let data = std::env::temp_dir().join(format!("nobledesktop-probe-{}", new_id()));
    let state = AppState::open(&data).unwrap();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tools/guest-probe");
    lock(&state.guests).install(&Package::from_folder(&folder).unwrap(), false).unwrap();

    let host = own_address();
    let (guarded, control) = (Listener::new(), Listener::new());
    guarded.check(host);
    control.check(host);

    let (asked, asked_control, commands) = (Notes::default(), Notes::default(), Notes::default());
    let (seen, seen_control, called) = (asked.clone(), asked_control.clone(), commands.clone());
    let app = tauri::Builder::default()
        .any_thread()
        .manage(state)
        .invoke_handler(move |invoke| {
            lock(&called).push(invoke.message.command().to_owned());
            false
        })
        .register_uri_scheme_protocol("tauri", move |_, request| desk(request.uri().query().unwrap_or_default(), host))
        .register_asynchronous_uri_scheme_protocol(SCHEME, move |context, request, responder| {
            lock(&seen).push(request.uri().path().to_owned());
            serve(context, request, responder);
        })
        .register_uri_scheme_protocol(CONTROL, move |context, request| {
            lock(&seen_control).push(request.uri().path().to_owned());
            let state = context.app_handle().state::<AppState>();
            let slot = slot(request.uri()).unwrap();
            let response = answer(&lock(&state.guests), slot, &request);
            without_header(response)
        })
        .build(tauri::generate_context!(test = true))
        .unwrap();
    for (scheme, port) in [(SCHEME, guarded.port), (CONTROL, control.port)] {
        let address = format!("http://tauri.localhost/?{scheme}={port}");
        WebviewWindowBuilder::new(&app, format!("desk-{scheme}"), WebviewUrl::External(address.parse().unwrap()))
            .additional_browser_args(BROWSER_ARGS)
            .data_directory(data.join("browser"))
            .inner_size(340.0, 260.0)
            .build()
            .unwrap();
    }

    let handle = app.handle().clone();
    let (watched, watched_control) = (asked.clone(), asked_control.clone());
    std::thread::spawn(move || {
        wait(Duration::from_secs(90), || {
            report(&watched).is_some() && report(&watched_control).is_some()
        });
        // The page still tries to leave, and what it has started may take a moment.
        std::thread::sleep(Duration::from_secs(8));
        handle.exit(0);
    });
    app.run_return(|_, _| {});
    // The browser may hold its files a little longer. The folder is a temporary one.
    let _ = std::fs::remove_dir_all(&data);

    println!(
        "guarded asked for {:?}\ncontrol asked for {:?}",
        notes(&asked),
        notes(&asked_control)
    );
    println!(
        "control by TCP: {:#?}\ncontrol by UDP: {:#?}",
        notes(&control.tcp),
        notes(&control.udp)
    );
    let (tried, reached) = report(&asked).expect("the guarded page ran to its end");
    let (tried_control, _) = report(&asked_control).expect("the control ran to its end");
    assert!(
        tried > 60 && tried == tried_control,
        "both tried everything: {tried}, {tried_control}"
    );
    assert!(
        !notes(&control.tcp).is_empty() && !notes(&control.udp).is_empty(),
        "without the header nothing came through either, so this run proves nothing"
    );
    assert_eq!(notes(&guarded.tcp), [] as [String; 0]);
    assert_eq!(notes(&guarded.udp), [] as [String; 0]);
    assert_eq!(reached, "", "something of this PC was open to the widget");
    assert_eq!(notes(&commands), ["list_guests"; 2], "only our own page may call commands");
}
