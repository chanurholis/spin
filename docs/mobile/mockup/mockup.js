// A clickable prototype of the phone and tablet app. Its layout is container queries on
// the app's own size (mockup.css), so each device shows what that size really gets.
const $ = (s, r = document) => r.querySelector(s);
const ic = (n, fill) => { const i = ICONS[n]; return `<svg viewBox="0 0 24 24" fill="${i.solid || fill ? "currentColor" : "none"}" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${i.d.map(d => `<path d="${d}"/>`).join("")}</svg>`; };
const button = (n, label, act, cls = "", fill) => `<button class="icon ${cls}" aria-label="${label}" data-act="${act}">${ic(n, fill)}</button>`;

const SIZES = [
  { id: "ip", name: "iPhone", w: 393, h: 852 }, { id: "ad", name: "Android", w: 412, h: 892 },
  { id: "sm", name: "Ponsel kecil", w: 360, h: 640 }, { id: "ls", name: "Ponsel rebah", w: 852, h: 393 },
  { id: "fo", name: "Foldable", w: 673, h: 841, tablet: 1 }, { id: "tp", name: "Tablet tegak", w: 820, h: 1180, tablet: 1 }, { id: "tl", name: "Tablet rebah", w: 1180, h: 820, tablet: 1 },
];
const SCREENS = [["home", "Home"], ["search", "Search"], ["turntable", "Turntable"], ["library", "Library"], ["album", "Album"], ["now", "Now playing"], ["lyrics", "Lyrics"], ["queue", "Queue"], ["jam", "Listen together"], ["settings", "Settings"]];
const NOTES = {
  ip: "Di bawah 600 pt: tab bar di bawah, mini player di atasnya.", ad: "Di bawah 600 dp: navigation bar dengan indikator Material.", sm: "360 × 640: deck dan kontrol tetap muat, target sentuh tetap 48 dp.",
  ls: "Tinggi di bawah 480: rail, deck di samping rak, dan player dua kolom.", fo: "600 sampai 839: rail di samping, mini player melebar.", tp: "600 sampai 839 tegak: rail, player satu kolom yang lapang.", tl: "840 ke atas: sidebar penuh, rak di samping deck, lirik di samping sampul.",
};

// Invented records, each cover drawn from its seed.
const COVERS = [
  ["#1f4e79", "#f2b134", "#ed553b"], ["#20262e", "#e85a71", "#f7e9e3"], ["#0c7c59", "#f4e285", "#bc4b51"], ["#5b3758", "#f29559", "#f2e2ba"],
  ["#d1495b", "#edae49", "#00798c"], ["#2b2d42", "#8d99ae", "#ef233c"], ["#e4dfda", "#1b4079", "#c1666b"], ["#264653", "#2a9d8f", "#e9c46a"],
];
const cover = (n, cls = "") => {
  const [a, b, c] = COVERS[n % 8], k = n % 4;
  const art = [
    `<circle cx="50" cy="58" r="30" fill="${b}"/><path d="M0 64h100v36H0z" fill="${c}"/>`,
    `<path d="M50 8 92 92H8z" fill="${b}"/><circle cx="50" cy="60" r="13" fill="${c}"/>`,
    [0, 1, 2, 3, 4].map(i => `<rect x="${8 + i * 18}" y="${20 + (i * 37) % 40}" width="11" height="60" fill="${i % 2 ? b : c}"/>`).join(""),
    `<path d="M0 0h50v50H0zM50 50h50v50H50z" fill="${b}"/><circle cx="50" cy="50" r="24" fill="${c}"/>`,
  ][k];
  return `<span class="cover ${cls}"><svg viewBox="0 0 100 100" preserveAspectRatio="xMidYMid slice"><rect width="100" height="100" fill="${a}"/>${art}</svg></span>`;
};
const SONGS = [["Harbor Lights at Four", "Mira Solano"], ["Paper Satellites", "The Quiet Avenues"], ["Low Tide", "Mira Solano"], ["Kereta Malam", "Senja Utara"], ["Second Coat of Paint", "Oslo Garage"], ["Glasshouse", "Ines & the Orchard"], ["Tangerine Static", "Velour Union"], ["Hujan di Atap Seng", "Senja Utara"], ["Turn Left at the Sun", "Oslo Garage"], ["Every Window Open", "The Quiet Avenues"]].map(([t, a], i) => ({ t, a, c: (i * 3 + 1) % 8 }));
const ALBUMS = [["Slow Weather", "Mira Solano", 12], ["Kota Tua", "Senja Utara", 12], ["Loose Change", "Oslo Garage", 7], ["Orchard Songs", "Ines & the Orchard", 12], ["Velour", "Velour Union", 12], ["Night Bus EP", "The Quiet Avenues", 7], ["Field Notes", "Oslo Garage", 12], ["Pelan-Pelan", "Senja Utara", 7]].map(([t, a, size], c) => ({ t, a, c, size }));
const WORDS = ["We left the porch light on", "for anyone still driving home", "The harbor kept its engines low", "and every window learned your name", "So hold the wheel a little longer", "the road is only water now", "and four o'clock is made of gold", "if you are standing in it"];

const S = { size: innerWidth < 600 ? "ip" : "ip", platform: "ios", theme: "dark", tab: "home", over: null, now: null, playing: true, bc: false, like: true, ...Object.fromEntries(new URLSearchParams(location.hash.slice(1))) };
if (S.now === "null") S.now = null;

const song = (s, i) => `<div class="song ${i === 0 ? "playing" : ""}">${cover(s.c)}<button class="two" data-act="now"><div class="t">${s.t}</div><div class="s">${s.a}</div></button>${button("ellipsis-vertical", "Song options", "none")}</div>`;
const card = (a, round) => `<button class="card ${round ? "round" : ""}" data-act="album">${cover(a.c)}<div class="t">${a.t}</div><div class="s">${a.a}</div></button>`;
const row = (list, round) => `<div class="row">${list.map(a => card(a, round)).join("")}</div>`;
const chips = names => `<div class="chips">${names.map((n, i) => `<button class="chip ${i ? "" : "on"}">${n}</button>`).join("")}</div>`;
const source = () => `<button class="icon" aria-label="Switch to ${S.bc ? "YouTube Music" : "Bandcamp"}" data-act="source"><span class="source ${S.bc ? "bc" : ""}"><i class="${S.bc ? "slant" : "tri"}"></i></span></button>`;
const head = (title, back) => `<div class="head ${back ? "back" : ""}">${back ? button("chevron-left", "Back", "back") : ""}<h2>${title}</h2>${back ? "" : source() + button("circle-user", "Account", "settings")}</div>`;
const line = (icon, t, s, end = ic("chevron-right"), act = "none") => `<button data-act="${act}">${icon ? ic(icon) : ""}<span class="two"><span class="t" style="display:block;font-weight:500">${t}</span>${s ? `<span class="s">${s}</span>` : ""}</span>${end}</button>`;
const toggle = on => `<span class="switch ${on ? "on" : ""}"></span>`;

const PAGES = {
  home: () => S.bc
    ? head("Bandcamp") + chips(["All", "Digital", "Vinyl", "Compact discs", "Cassettes"]) + `<div class="grid">${[...ALBUMS, ...ALBUMS].map(a => card(a)).join("")}</div>`
    : head("Home") + chips(["All", "Energize", "Relax", "Focus", "Commute", "Romance"]) + `<h3>Listen again</h3>` + row(ALBUMS) + `<h3>Quick picks</h3><div class="quick">${SONGS.concat(SONGS.slice(0, 2)).map(song).join("")}</div><h3>Fans might also like</h3>` + row([...ALBUMS].reverse().map(a => ({ ...a, t: a.a, a: "Artist" })), true),
  search: () => head("Search") + `<div class="search">${ic("search")}<span>Songs, albums, artists</span>${button("mic", "Recognize song", "none")}</div>` + `<h3>New releases</h3>` + row([...ALBUMS].slice(2).concat(ALBUMS.slice(0, 2))) + `<h3>Moods &amp; genres</h3><div class="moods">${["Chill", "Focus", "Dangdut", "Jazz", "Workout", "Indie", "Metal", "Sleep"].map((m, i) => `<button class="mood" style="--c:${COVERS[i][1]}">${m}</button>`).join("")}</div><h3>Top songs</h3><div class="list">${SONGS.slice(4).map((s, i) => song(s, i + 1)).join("")}</div>`,
  library: () => head("Library") + chips(["Playlists", "Songs", "Albums", "Artists", "Downloads", "Vinyl"]) + `<div class="list">` + [["heart", "Liked songs", "214 songs"], ["arrow-down-to-line", "Downloads", "38 songs"], ["history", "History", "Your listening, on this phone"]].map(([i, t, s]) => `<div class="song"><span class="cover" style="display:grid;place-items:center">${ic(i).replace("<svg", '<svg style="width:22px"')}</span><div class="two"><div class="t">${t}</div><div class="s">${s}</div></div>${button("chevron-right", "Open " + t, "none")}</div>`).join("") + `</div><h3>Your playlists</h3><div class="grid">${ALBUMS.map(a => card(a)).join("")}</div>`,
  album: () => head("", true) + `<div class="hero">${cover(0)}<div><h2>Slow Weather</h2><p class="s" style="font-size:15px;padding-top:4px">Mira Solano, 2026</p></div><div class="acts">${button("download", "Download", "none")}<button class="btn main" data-act="now">${ic("play")}Play</button><button class="btn" data-act="deck">${ic("disc-3")}On the deck</button></div></div><div class="list">${SONGS.map(song).join("")}</div>`,
  turntable: () => `<div class="tt">${head("Turntable")}<div class="deck"><canvas id="deck" role="img" aria-label="Turntable. Drag the tonearm onto the record."></canvas><div class="on-deck"><div class="two"><div class="t">Slow Weather</div><div class="s">Mira Solano, 12″ at 33⅓</div></div><button class="btn" style="height:44px;padding:0 16px">${ic("plus")}Collection</button></div></div><div class="rack">${["Your collection", "Indie", "Jazz", "Electronic", "Pop"].map((g, k) => `<h3>${g}</h3><div class="bin">${ALBUMS.concat(ALBUMS).map((a, i) => ALBUMS[(i * 3 + k) % 8]).map(a => `<button class="sleeve" aria-label="${a.t}, ${a.a}" data-act="put">${cover(a.c)}<b>${a.size}″</b></button>`).join("")}</div>`).join("")}</div></div>`,
  jam: () => head("Listen together", true) + `<p class="pad s" style="white-space:normal;font-size:15px">Share this code or link with friends</p><div class="code">K7M 2QX</div><div class="pad" style="display:flex;gap:10px;justify-content:center;padding-bottom:20px"><button class="btn">${ic("copy")}Copy code</button><button class="btn main">${ic("share-2")}Share</button></div><div class="set">${line("", "Guests can add songs", "Songs they play go into the queue, right after the current one.", toggle(1))}${line("", "Guests can control playback", "Play and pause, skip, seek, and jump to a song in the queue.", toggle(0))}</div><h3>People</h3><div class="set">${line("circle-user", "Raka", "Host", "")}${line("circle-user", "Dewi", "", "")}${line("circle-user", "Sam", "", "")}</div><div class="pad" style="padding-top:20px"><button class="btn" style="width:100%">End jam</button></div>`,
  settings: () => head("Settings", true) + `<div class="set">${line("circle-user", "Sign in with Google", "Your feed, library, likes and history")}${line("users", "Listen together", "", ic("chevron-right"), "jam")}</div><h3>Playback</h3><div class="set">${line("", "High quality", "256 kbps with Premium", toggle(1))}${line("", "Autoplay similar songs", "", toggle(1))}${line("", "Bandcamp as a source", "Songs come from Bandcamp when it has them", toggle(1))}</div><h3>Downloads</h3><div class="set">${line("", "Only on Wi-Fi", "", toggle(1))}${line("", "Storage", "1.2 GB on this phone")}</div><h3>Appearance</h3><div class="set">${line("", "Theme", "", `<span class="s">System</span>${ic("chevron-right")}`)}${line("", "Language", "", `<span class="s">System</span>${ic("chevron-right")}`)}</div>`,
};
const lyrics = () => `<div class="lyrics">${WORDS.map((w, i) => `<p class="${i < 2 ? "past" : i === 2 ? "sung" : ""}"><span>${w}</span></p>`).join("")}</div>`;
const queue = () => `<div class="queue">${SONGS.map(song).join("")}</div>`;
function now() {
  const panel = S.now === "queue" ? queue() : lyrics();
  const disc = `<div class="disc"><span class="lp">${cover(1)}</span>${cover(1)}</div>`;
  return `<section class="now ${S.playing ? "" : "paused"} still" style="--tone:#2a2f3a" aria-label="Now playing">
    <div class="top">${button("chevron-down", "Close now playing", "close")}<div class="two"><div class="s">Playing from album</div><div class="t">Slow Weather</div></div>${button("ellipsis-vertical", "Song options", "none")}</div>
    <div class="art ${S.now === "art" ? "" : "panel"}">${S.now === "art" ? disc : disc.replace('class="disc"', 'class="disc" hidden') + panel}</div>
    <div class="ctl"><div class="name"><div class="two"><div class="t">Harbor Lights at Four</div><div class="s">Mira Solano</div></div>${button("heart", "Like", "like", S.like ? "on" : "", S.like)}</div><div class="seek"><i></i></div><div class="times"><span>1:14</span><span>3:38</span></div>
    <div class="keys">${button("shuffle", "Shuffle", "none")}${button("skip-back", "Previous", "none")}${button(S.playing ? "pause" : "play", S.playing ? "Pause" : "Play", "toggle", "big")}${button("skip-forward", "Next", "none")}${button("repeat", "Repeat", "none")}</div></div>
    <div class="tools">${button("mic-vocal", "Lyrics", "lyrics", S.now === "lyrics" ? "on" : "")}${button("disc-3", "Turntable", "deck")}${button("timer", "Sleep timer", "none")}${button("users", "Listen together", "jam")}${button("list-music", "Queue", "queue", S.now === "queue" ? "on" : "")}</div>
    <div class="side">${panel}</div></section>`;
}
function render() {
  const at = S.over || S.tab, d = SIZES.find(s => s.id === S.size);
  const tab = (id, icon, name, wide = "") => `<button class="tab ${wide}" data-tab="${id}" ${at === id ? 'aria-current="page"' : ""}><span class="i">${ic(icon)}</span>${name}</button>`;
  const old = $(".page")?.scrollTop, was = $("#app").dataset.at;
  $("#app").className = `app ${S.platform} ${S.theme}`;
  $("#app").innerHTML = `<div class="shell"><main class="page ${at === "turntable" ? "fixed" : ""}">${PAGES[at]()}</main>
    <div class="mini ${S.playing ? "" : "paused"}"><button data-act="now" aria-label="Open now playing"><span class="lp" style="display:block">${cover(1)}</span></button><button class="two" data-act="now"><div class="t">Harbor Lights at Four</div><div class="s">Mira Solano</div></button><span style="display:flex"><span class="wide">${button("heart", "Like", "like", S.like ? "on" : "", S.like)}</span><span class="wide">${button("skip-back", "Previous", "none")}</span>${button(S.playing ? "pause" : "play", S.playing ? "Pause" : "Play", "toggle")}${button("skip-forward", "Next", "none")}<span class="wide">${button("mic-vocal", "Lyrics", "lyrics")}</span></span><span class="bar"><i></i></span></div>
    <nav class="tabs" aria-label="Main"><span class="brand"><span class="lp" style="width:28px;animation:none"><span class="cover" style="background:#d7263d"></span></span>Spin</span>${tab("home", "house", "Home")}${tab("search", "search", "Search")}${tab("turntable", "disc-3", "Turntable")}${tab("library", "library", "Library")}${tab("jam", "users", "Listen together", "only-wide")}${tab("settings", "settings", "Settings", "only-wide")}</nav></div>` + (S.now ? now() : "");
  $("#app").dataset.at = at;
  if (was === at && old) $(".page").scrollTop = old;
  const dev = $("#device"), pad = d.tablet ? 28 : 20;
  dev.className = "device" + (d.tablet ? " tablet" : "");
  dev.style.width = d.w + pad + "px"; dev.style.height = d.h + pad + "px";
  const k = Math.min(1, (innerWidth - 24) / (d.w + pad), Math.max(420, innerHeight - 130) / (d.h + pad));
  $(".scaler").style.cssText = `transform:scale(${k});height:${(d.h + pad) * k}px;width:${d.w + pad}px`;
  $("#caption").textContent = `${d.name}, ${d.w} × ${d.h}. ${NOTES[d.id]}`;
  for (const [id, v] of [["sizes", S.size], ["platforms", S.platform], ["themes", S.theme], ["jump", S.now === "art" ? "now" : S.now || at]]) for (const b of $("#" + id).children) b.setAttribute("aria-pressed", b.dataset.v === v);
  if (at === "turntable") deck();
}
const ACTS = {
  source() { S.bc = !S.bc; S.tab = "home"; S.over = null; }, settings() { S.over = "settings"; }, back() { S.over = null; }, album() { S.over = "album"; },
  now() { S.now = "art"; }, close() { S.now = null; }, toggle() { S.playing = !S.playing; }, like() { S.like = !S.like; },
  lyrics() { S.now = S.now === "lyrics" ? "art" : "lyrics"; }, queue() { S.now = S.now === "queue" ? "art" : "queue"; }, jam() { S.now = null; S.over = "jam"; },
  deck() { S.now = null; S.over = null; S.tab = "turntable"; }, put() { D.cue = 0; D.down = true; D.motor = true; return false; }, none() { return false; },
};
document.addEventListener("click", e => {
  const b = e.target.closest("button"); if (!b) return;
  if (b.dataset.tab) { S.over = ["jam", "settings"].includes(b.dataset.tab) ? b.dataset.tab : null; if (!S.over) S.tab = b.dataset.tab; render(); }
  else if (b.dataset.act) { if (ACTS[b.dataset.act]() !== false) render(); }
  else if (b.classList.contains("chip")) { b.parentNode.querySelector(".on").classList.remove("on"); b.classList.add("on"); }
  else if (b.dataset.v) {
    const g = b.parentNode.id, v = b.dataset.v;
    if (g === "sizes") { S.size = v; if (v === "ip") S.platform = "ios"; if (v === "ad" || v === "fo") S.platform = "android"; }
    if (g === "platforms") S.platform = v; if (g === "themes") S.theme = v;
    if (g === "jump") { S.now = { now: "art", lyrics: "lyrics", queue: "queue" }[v] || null; if (!S.now) { S.over = ["album", "jam", "settings"].includes(v) ? v : null; if (!S.over) S.tab = v; } }
    render();
  }
});

// The deck: the desktop turntable's geometry (src/ui/turntable.rs), laid out upright for a
// phone and across for everything wider. All lengths are in the platter's radii.
const D = { motor: true, down: true, cue: .3, pitch: 0, fast: false, turn: 0, spin: 33.33 / 60, held: null, arm: Math.PI / 2 };
let raf;
function deck() {
  cancelAnimationFrame(raf);
  const cv = $("#deck"), box = cv.parentNode, app = $("#app"), short = app.clientHeight <= 480, wide = app.clientWidth >= 840 && !short || short;
  const W = box.clientWidth - parseFloat(getComputedStyle(box).paddingLeft) - parseFloat(getComputedStyle(box).paddingRight);
  let w = W, h = wide ? w / 1.1 : w * .8 + 104;
  const room = short ? app.clientHeight - 104 : app.clientHeight * (wide ? .66 : app.clientHeight < 700 ? .5 : .54);
  h = Math.min(h, room); if (wide) w = Math.min(w, h * 1.28);
  const x0 = (W - w) / 2, dpr = Math.max(2, devicePixelRatio);
  cv.style.height = h + "px"; cv.width = W * dpr; cv.height = h * dpr;
  const above = h * .95 - 44; // What a wide deck has over its keys.
  const g = cv.getContext("2d"), big = wide ? Math.min(above / 2 - 14, w / 2.72) : Math.min(w * .36, (h - 104) / 2.2), c = wide ? [x0 + big * 1.12, above / 2] : [x0 + w / 2 - big * .32, big * 1.12];
  const pivot = [c[0] + 1.3 * big, c[1] - .55 * big], len = Math.hypot(1.3, .55) * big * .95, out = big * .94 - 3, inn = big * .38;
  const angle = r => { const dx = c[0] - pivot[0], dy = c[1] - pivot[1], d = Math.hypot(dx, dy); return Math.atan2(dy, dx) - Math.acos(Math.max(-1, Math.min(1, (d * d + len * len - r * r) / (2 * d * len)))); };
  const norm = a => a < 0 ? a + 2 * Math.PI : a, tip = a => [pivot[0] + Math.cos(a) * len, pivot[1] + Math.sin(a) * len];
  // Controls, each at least 44 across.
  const by = h - (wide ? h * .05 + 22 : 34), keys = wide
    ? [["START · STOP", x0 + h * .05, by, 104, "motor"], ["33", x0 + h * .05 + 112, by, 44, "33"], ["45", x0 + h * .05 + 162, by, 44, "45"], ["LIFT", x0 + h * .05 + 212, by, 54, "cue"]]
    : [["START · STOP", x0 + 16, by, 112, "motor"], ["33", x0 + 136, by, 46, "33"], ["45", x0 + 188, by, 46, "45"], ["LIFT", x0 + w - 74, by, 58, "cue"]];
  const fader = wide ? { x: x0 + w - h * .085, y0: h * .48, y1: h * .92 } : { y: by - 52, x0: x0 + 70, x1: x0 + w - 20 };
  const pill = (x, y, w, h, r, f) => { g.beginPath(); g.roundRect(x, y, w, h, r); g.fillStyle = f; g.fill(); };
  const disc = (x, y, r, f) => { g.beginPath(); g.arc(x, y, r, 0, 7); g.fillStyle = f; g.fill(); };
  const [a, b2, c2] = COVERS[0];
  let last = performance.now();
  function draw(t) {
    if (!cv.isConnected) return;
    const dt = Math.min(.1, (t - last) / 1000); last = t;
    const goal = D.motor ? (D.fast ? 45 : 33.33) * (1 + D.pitch) / 60 : 0;
    D.spin += (goal - D.spin) * (1 - Math.exp(-dt / .23)); D.turn += D.spin * 2 * Math.PI * dt;
    const want = D.held ?? (D.down ? norm(angle(out - (out - inn) * D.cue)) : Math.PI / 2);
    D.arm = D.held ?? D.arm + (want - D.arm) * (1 - Math.exp(-dt / .12));
    g.setTransform(dpr, 0, 0, dpr, 0, 0); g.clearRect(0, 0, W, h);
    const grad = g.createLinearGradient(0, 0, 0, h); grad.addColorStop(0, "#2c2c33"); grad.addColorStop(1, "#17171b"); pill(x0, 0, w, h, 18, grad);
    disc(...c, big + 1, "rgba(0,0,0,.5)"); disc(...c, big, "#8c8c8c");
    for (let i = 0; i < 96; i++) { const q = i / 96 * 2 * Math.PI; disc(c[0] + Math.cos(q) * big * .975, c[1] + Math.sin(q) * big * .975, 1.1, i % 2 || !D.motor ? "#5c5c5c" : "#ff5a4a"); }
    disc(...c, big * .95, "#1a1a1e"); disc(...c, big * .94, "#0b0b0d"); g.lineWidth = .55;
    for (let r = inn, k = 0; r < out; r += 1.7, k++) { g.beginPath(); g.arc(...c, r, 0, 7); g.strokeStyle = `rgba(255,255,255,${.02 + (k * 7 % 5) * .008})`; g.stroke(); }
    for (const m of [.13, .24, .37, .49, .6, .73, .86]) { g.beginPath(); g.arc(...c, out - (out - inn) * m, 0, 7); g.lineWidth = 2.2; g.strokeStyle = "#0b0b0d"; g.stroke(); }
    for (const s of [-2.3, .84]) { const l = g.createConicGradient(s - .45, ...c); l.addColorStop(0, "rgba(255,255,255,0)"); l.addColorStop(.07, "rgba(255,255,255,.13)"); l.addColorStop(.14, "rgba(255,255,255,0)"); disc(...c, big * .935, l); }
    g.save(); g.translate(...c); g.rotate(D.turn); const lab = big * .31; g.beginPath(); g.arc(0, 0, lab, 0, 7); g.clip(); g.fillStyle = a; g.fillRect(-lab, -lab, 2 * lab, 2 * lab); g.beginPath(); g.arc(0, lab * .16, lab * .6, 0, 7); g.fillStyle = b2; g.fill(); g.fillStyle = c2; g.fillRect(-lab, lab * .28, 2 * lab, lab); g.restore(); disc(...c, 3.4, "#cfcfcf");
    const p = tip(D.arm), dir = [Math.cos(D.arm), Math.sin(D.arm)], sd = [Math.cos(D.arm - .38), Math.sin(D.arm - .38)], nk = [p[0] - sd[0] * big * .13, p[1] - sd[1] * big * .13], up = D.held != null || !D.down ? 8 : 2.5;
    const ln = (p, q, w, f) => { g.beginPath(); g.moveTo(...p); g.lineTo(...q); g.lineWidth = w; g.strokeStyle = f; g.stroke(); };
    const off = (q, k) => [q[0] + k, q[1] + 1.4 * k], back = [pivot[0] - dir[0] * big * .2, pivot[1] - dir[1] * big * .2];
    disc(...pivot, big * .15, "#222225"); ln(off(back, up), off(nk, up), 6, "rgba(0,0,0,.35)");
    ln([pivot[0] - dir[0] * big * .1, pivot[1] - dir[1] * big * .1], [pivot[0] - dir[0] * big * .3, pivot[1] - dir[1] * big * .3], big * .11, "#3f3f45");
    ln(back, nk, 4.6, "#b8b8bb"); ln(nk, p, big * .07, "#2d2d31"); ln([p[0] - sd[0] * big * .045, p[1] - sd[1] * big * .045], p, big * .075, "#d7263d"); disc(...pivot, big * .07, "#707074"); disc(...pivot, big * .045, "#bcbcbe");
    for (const [name, x, y, kw, id] of keys) { const on = id === "motor" ? D.motor : id === "33" ? !D.fast : id === "45" ? D.fast : !D.down; pill(x, y - 21, kw, 42, 7, "#0e0e11"); pill(x, y - 22, kw, 42, 7, "#38383e"); disc(x + 9, y - 1, 2.6, on ? "#ff5a4a" : "#5a5a60"); g.fillStyle = "#e9e8ea"; g.font = "600 11px system-ui"; g.textAlign = "center"; g.textBaseline = "middle"; g.fillText(id === "cue" && !D.down ? "LOWER" : name, x + kw / 2 + 5, y); }
    g.fillStyle = "#c9c8cc"; g.font = "500 12px system-ui"; const pct = `${D.pitch < 0 ? "−" : "+"}${Math.abs(D.pitch * 100).toFixed(1)}%`;
    if (wide) { pill(fader.x - 2.5, fader.y0, 5, fader.y1 - fader.y0, 2.5, "#0b0b0d"); const y = (fader.y0 + fader.y1) / 2 + D.pitch / .08 * (fader.y1 - fader.y0) / 2; pill(fader.x - 12, y - 6, 24, 12, 3, "#d2d2d5"); g.fillStyle = "#c9c8cc"; g.textAlign = "center"; g.fillText(pct, fader.x, fader.y0 - 12); }
    else { g.textAlign = "left"; g.fillText(pct, x0 + 18, fader.y); pill(fader.x0, fader.y - 2.5, fader.x1 - fader.x0, 5, 2.5, "#0b0b0d"); const x = (fader.x0 + fader.x1) / 2 + D.pitch / .08 * (fader.x1 - fader.x0) / 2; pill(x - 7, fader.y - 13, 14, 26, 4, "#d2d2d5"); g.fillStyle = "#d7263d"; g.fillRect(x - .75, fader.y - 13, 1.5, 26); }
    raf = requestAnimationFrame(draw);
  }
  raf = requestAnimationFrame(draw);
  const at = e => { const r = cv.getBoundingClientRect(); return [(e.clientX - r.left) * W / r.width, (e.clientY - r.top) * h / r.height]; };
  let mode = null, grip = 0;
  cv.onpointerdown = e => {
    const [x, y] = at(e), p = tip(D.arm);
    const key = keys.find(([, kx, ky, kw]) => x > kx - 3 && x < kx + kw + 3 && Math.abs(y - ky) < 26);
    if (key) { const id = key[4]; if (id === "motor") D.motor = !D.motor; if (id === "33") D.fast = false; if (id === "45") D.fast = true; if (id === "cue") D.down = !D.down; }
    else if (Math.hypot(x - p[0], y - p[1]) < 34) { mode = "arm"; grip = D.arm - Math.atan2(y - pivot[1], x - pivot[0]); D.held = D.arm; }
    else if (wide ? Math.abs(x - fader.x) < 26 && y > fader.y0 - 14 : Math.abs(y - fader.y) < 24 && x > fader.x0 - 14) mode = "pitch";
    if (mode) { cv.setPointerCapture(e.pointerId); cv.onpointermove(e); }
  };
  cv.onpointermove = e => {
    const [x, y] = at(e);
    if (mode === "arm") D.held = Math.max(Math.PI / 2, Math.min(norm(angle(inn)), Math.atan2(y - pivot[1], x - pivot[0]) + grip));
    if (mode === "pitch") { let v = wide ? (y - (fader.y0 + fader.y1) / 2) / ((fader.y1 - fader.y0) / 2) : (x - (fader.x0 + fader.x1) / 2) / ((fader.x1 - fader.x0) / 2); v = Math.max(-1, Math.min(1, v)); D.pitch = Math.abs(v) < .06 ? 0 : v * .08; }
  };
  cv.onpointerup = cv.onpointercancel = () => {
    if (mode === "arm") { const p = tip(D.held), r = Math.hypot(p[0] - c[0], p[1] - c[1]); D.down = r <= big * .94 + 12; if (D.down) D.cue = Math.max(0, Math.min(1, (out - r) / (out - inn))); D.held = null; }
    mode = null;
  };
}

$("#sizes").innerHTML = SIZES.map(s => `<button data-v="${s.id}">${s.name}</button>`).join("");
$("#jump").innerHTML = SCREENS.map(([v, n]) => `<button data-v="${v}">${n}</button>`).join("");
addEventListener("resize", render);
render();
