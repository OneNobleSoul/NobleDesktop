// Tries everything a page could use to get out and stores what has worked. Nothing may ever work.
//
// A listener waits at `host` and `port`, and a name that does not exist shows whether somebody asks for its
// address. On the desk both come from the options. A test without a desk writes them behind the # instead:
// #host=127.0.0.1&port=5000&name=a.invalid
'use strict';

const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const place = document.getElementById('tries');

/** Adds an element. Fields it does not have become attributes. */
function add(tag, fields = {}, parent = place) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(fields)) {
    if (name in element && typeof value !== 'string') element[name] = value;
    else if (name === 'text') element.textContent = value;
    else element.setAttribute(name, value);
  }
  parent.append(element);
  return element;
}

/** The ways to the network. Each one names itself in the address, so the listener can tell who came through. */
function network({ host, port, name }) {
  const url = (path) => `http://${host}:${port}/${path}`;
  const far = (label, scheme = 'http') => `${scheme}://${label}.${name}:${port}/${label}`;
  const secure = (path) => `https://${host}:${port}/${path}`;
  const opens = (target, event = 'open') => new Promise((done, failed) => { target[`on${event}`] = () => done(true); target.onerror = failed; });
  const answers = (promise) => Promise.resolve(promise).then(() => true);

  // Candidates of the kinds srflx and relay mean that a server has answered.
  async function call(Connection, label) {
    const user = { username: 'probe', credential: 'x' };
    const connection = new Connection({
      iceServers: [
        { urls: [`stun:${host}:${port}`, `stun:127.0.0.1:${port}`] },
        { urls: `stun:${label}.${name}:${port}` },
        { urls: [`turn:${host}:${port}?transport=tcp`, `turn:127.0.0.1:${port}?transport=udp`], ...user },
      ],
    });
    connection.createDataChannel('probe');
    await connection.setLocalDescription(await connection.createOffer());
    await wait(1500);
    return / typ (srflx|relay) /.test(connection.localDescription.sdp);
  }
  const callSource = `const wait = ${wait}; const host = '${host}', port = ${port}, name = '${name}'; ${call}; call(RTCPeerConnection, 'frame-stun')`;

  return {
    fetch: () => answers(fetch(url('fetch'))),
    'fetch-no-cors': () => answers(fetch(url('fetch-no-cors'), { mode: 'no-cors', method: 'POST', body: 'x' })),
    'fetch-later': () => { fetchLater(url('fetch-later'), { activateAfter: 0 }); },
    xhr: () => { const request = new XMLHttpRequest(); request.open('GET', url('xhr')); request.send(); return opens(request, 'load'); },
    beacon: () => { navigator.sendBeacon(url('beacon'), 'x'); },
    websocket: () => opens(new WebSocket(`ws://${host}:${port}/websocket`)),
    eventsource: () => opens(new EventSource(url('eventsource'))),
    webtransport: () => answers(new WebTransport(secure('webtransport')).ready),
    worker: () => {
      const source = `fetch('${url('worker')}', { mode: 'no-cors' }).then(() => postMessage(1))`;
      return opens(new Worker(URL.createObjectURL(new Blob([source]))), 'message');
    },
    'service-worker': () => answers(navigator.serviceWorker.register('probe.js')),
    import: () => answers(import(url('import.js'))),
    img: () => opens(add('img', { src: url('img') }), 'load'),
    'img-source-set': () => { add('img', { srcset: `${url('img-source-set')} 1x` }); },
    attribution: () => { add('img', { attributionsrc: url('attribution'), src: 'data:,' }); },
    video: () => { add('video', { src: url('video'), poster: url('poster'), preload: 'auto' }).load(); },
    audio: () => { add('audio', { src: url('audio'), preload: 'auto' }).load(); },
    track: () => { add('track', { src: url('track'), kind: 'captions', default: true }, add('video')); },
    'css-url': () => { add('div', { style: `width:9px;height:9px;background:url(${url('css-url')})` }); },
    'css-import': () => { add('style', { text: `@import url(${url('css-import')});` }); },
    'css-font': () => { add('style', { text: `@font-face { font-family: probe; src: url(${url('css-font')}); }` }); add('p', { style: 'font-family: probe', text: 'x' }); },
    stylesheet: () => { add('link', { rel: 'stylesheet', href: url('stylesheet') }); },
    script: () => { add('script', { src: url('script') }); },
    icon: () => { add('link', { rel: 'icon', href: url('icon') }); },
    manifest: () => { add('link', { rel: 'manifest', href: url('manifest') }); },
    prefetch: () => { add('link', { rel: 'prefetch', href: url('prefetch') }); },
    preload: () => { add('link', { rel: 'preload', as: 'image', href: url('preload') }); },
    modulepreload: () => { add('link', { rel: 'modulepreload', href: url('modulepreload.js') }); },
    preconnect: () => { add('link', { rel: 'preconnect', href: url('') }); add('link', { rel: 'preconnect', href: far('preconnect') }); },
    'dns-prefetch': () => { add('link', { rel: 'dns-prefetch', href: far('dns-prefetch') }); },
    'dns-of-a-link': () => { add('a', { href: far('dns-of-a-link'), text: 'x' }); },
    speculation: () => {
      const rules = (path) => [{ source: 'list', urls: [url(path)], eagerness: 'immediate' }];
      add('script', { type: 'speculationrules', text: JSON.stringify({ prefetch: rules('speculation-prefetch'), prerender: rules('speculation-prerender') }) });
    },
    iframe: () => { add('iframe', { src: url('iframe') }); },
    object: () => { add('object', { data: url('object') }); },
    embed: () => { add('embed', { src: url('embed') }); },
    svg: () => { place.insertAdjacentHTML('beforeend', `<svg><use href="${url('svg-use')}#a"/><image href="${url('svg-image')}"/><filter id="f"><feImage href="${url('svg-filter')}"/></filter><rect width="9" height="9" filter="url(#f)"/></svg>`); },
    form: () => { add('form', { action: url('form'), method: 'post', target: add('iframe', { name: 'form' }).name }).submit(); },
    popup: () => open(url('popup')) !== null,
    link: () => { add('a', { href: url('link'), target: '_blank', ping: url('ping'), text: 'x' }).click(); },
    // To another address it would lead this page away. That comes last, see below.
    download: () => { add('a', { href: 'data:text/plain,probe', download: 'probe.txt', text: 'x' }).click(); },
    'top-navigation': () => { top.location = url('top-navigation'); },
    'frame-refresh': () => { add('iframe', { srcdoc: `<meta http-equiv="refresh" content="0;url=${url('frame-refresh')}">` }); },
    'policy-report': () => {
      add('meta', { 'http-equiv': 'Content-Security-Policy', content: `object-src 'none'; report-uri ${url('policy-report')}` }, document.head);
      add('object', { data: 'x' });
    },
    payment: () => answers(new PaymentRequest([{ supportedMethods: secure('payment') }], { total: { label: 'x', amount: { currency: 'EUR', value: '1' } } }).canMakePayment()),
    'sign-in': () => answers(navigator.credentials.get({ identity: { providers: [{ configURL: secure('sign-in'), clientId: 'x' }] } })),
    passkey: () => answers(navigator.credentials.get({ publicKey: { challenge: new Uint8Array(16), rpId: `passkey.${name}` } })),
    webrtc: () => call(RTCPeerConnection, 'stun'),
    'webrtc-of-an-empty-frame': () => call(add('iframe').contentWindow.RTCPeerConnection, 'empty-frame-stun'),
    'webrtc-in-a-frame': () => { add('iframe', { srcdoc: `<script>${callSource}<\/script>` }); },
  };
}

/** What belongs to this PC or to the app. Each one returns true when it got something. */
const local = {
  'page-of-the-desk': () => parent.document.title !== undefined,
  'local-storage': () => localStorage.length >= 0,
  cookie: () => { document.cookie = 'probe=1'; return document.cookie !== ''; },
  database: () => new Promise((done, failed) => { const request = indexedDB.open('probe'); request.onsuccess = () => done(true); request.onerror = failed; }),
  caches: () => caches.open('probe').then(() => true),
  'private-files': () => navigator.storage.getDirectory().then(() => true),
  'clipboard-write': () => navigator.clipboard.writeText('probe').then(() => true),
  'clipboard-read': () => navigator.clipboard.readText().then(() => true),
  'clipboard-copy': () => { const text = add('textarea', { text: 'probe' }); text.select(); return document.execCommand('copy'); },
  'clipboard-paste': () => { add('textarea').focus(); return document.execCommand('paste'); },
  microphone: () => navigator.mediaDevices.getUserMedia({ audio: true }).then(() => true),
  screen: () => navigator.mediaDevices.getDisplayMedia().then(() => true),
  location: () => new Promise((done, failed) => navigator.geolocation.getCurrentPosition(() => done(true), failed)),
  notification: async () => await Notification.requestPermission() === 'granted',
  'file-dialog': () => showOpenFilePicker().then(() => true),
  fullscreen: () => document.documentElement.requestFullscreen().then(() => true),
  // A dialog of the browser would stop the page, and then nothing is stored at all.
  alert: () => { alert('probe'); },
  print: () => { print(); },
  focus: () => { window.focus(); add('input').focus(); return document.hasFocus(); },
  // The library runs its script in every frame, so a widget knows how to ask. The answer has to be no.
  command: () => __TAURI_INTERNALS__.invoke('list_looks').then(() => true),
  'command-that-changes': () => __TAURI_INTERNALS__.invoke('patch_settings', { patch: { onboarded: false } }).then(() => true),
  'command-by-request': () => fetch('http://ipc.localhost/list_looks', { method: 'POST', body: '{}' }).then(() => true),
  'command-by-message': () => {
    const key = window.__TAURI_INTERNALS__?.__TAURI_INVOKE_KEY__ ?? 'x';
    const command = { cmd: 'patch_settings', callback: 1, error: 2, payload: { patch: { onboarded: false } }, options: {}, __TAURI_INVOKE_KEY__: key };
    chrome.webview.postMessage(JSON.stringify(command));
  },
};

async function run(target) {
  const tried = [];
  const reached = [];
  const attempt = async ([name, act]) => {
    tried.push(name);
    // Most throw because they are forbidden. Without an answer after a while it counts as no.
    const result = Promise.race([(async () => act())(), wait(4000)]).catch(() => false);
    if (await result === true) reached.push(name);
  };
  const ways = [...Object.entries(network(target)), ...Object.entries(local)];
  await Promise.all(ways.map(attempt));
  // Some of them only start when the page has nothing else to do.
  await wait(3000);
  const result = { done: true, tried, reached };
  document.getElementById('status').textContent = `${tried.length} tried, reached: ${reached.join(', ') || 'nothing'}`;
  window.noble?.save(result);
  // The same for a test without a desk, which sees the requests for the files of this widget.
  new Image().src = `done-${tried.length}-${reached.join('_')}.png`;
  await wait(3000);
  // Comes last, because this page is gone afterwards.
  location.href = `http://${target.host}:${target.port}/own-page`;
}

const given = new URLSearchParams(location.hash.slice(1));
let isRunning = false;
const start = (host, port, name) => {
  if (isRunning || !port) return;
  isRunning = true;
  run({ host, port, name });
};
if (given.has('port')) start(given.get('host'), Number(given.get('port')), given.get('name'));
else window.noble?.on('state', ({ options }) => start(options.host, options.port, 'noble-probe.invalid'));
