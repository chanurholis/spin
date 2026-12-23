# Spin landing page: mockup

The design for `site/index.html`, written for whoever implements it. The current page is Aeri's, renamed: it still sells "YouTube Music, without the browser" with Aeri's screenshots (the ghost icon and the name Aeri are visible in every shot that shows the sidebar), a WebGL background, a scroll library, a canvas lyrics demo and a 3D marquee. This mockup replaces it with a quieter, lighter page whose hero is the turntable and whose second message is the two sources. Everything it promises is checked against `README.md`, `PRIVACY.md`, `src/ui/turntable.rs` and `src/ui/bandcamp.rs`; the "Facts" section at the end lists the claims and where each comes from, so copy can be edited without drifting from the app.

Principles, in order:

1. **Honest.** No claim the app can't keep. Measurements say what was measured and on what. The fork is named in the hero's neighborhood, not hidden in the FAQ.
2. **Quiet luxury.** Deep neutral blacks (vinyl, not blue-black), one accent (`#D7263D`), lots of air, a tight display face, hairline rules instead of boxes where possible. One moving thing on the page: the record. Nothing glows, parallaxes or follows the pointer.
3. **Light.** The page must feel like the app: no library, no build step, no WebGL, no render-blocking script, no image above the fold. The budget is at the end.
4. **Delete first.** The current `index.html` is 57 KB, `main.js` 31 KB, `styles.css` 39 KB, `img/` 44 MB. The target is under a third of each; the keep/remove list says what goes.

---

## 1. Page structure

| # | id | Section | One line |
| --- | --- | --- | --- |
| 0 | `nav` | Navigation | Wordmark, five anchors, GitHub, Download |
| 1 | `top` | Hero | "Put a record on." + a CSS record turning at 33⅓ |
| 2 | – | Proof strip | 14 MB · ~130 MB · 0 frames idle · 2 sources |
| 3 | `turntable` | The turntable | Real screenshot, four callouts, the vinyl collection |
| 4 | `sources` | Two sources | YouTube Music ⇄ Bandcamp, and Bandcamp as an audio source |
| 5 | `light` | Light and fast | The comparison table and three engine notes |
| 6 | `themes` | Lyrics and looks | Synced lyrics + 30 themes, side by side |
| 7 | `features` | Everything else | Nine short cards |
| 8 | `aeri` | Built on Aeri · Privacy | The fork notice and "collects nothing" |
| 9 | `download` | Download | Three platforms, the Linux one-liner, the no-release state |
| 10 | `faq` | FAQ | Eight questions |
| 11 | – | Footer | Links and the disclaimer |

Dropped from the current page: the stats count-up, the bento of nine glow cards plus four feature rows (merged into 3, 4, 7), the interactive lyrics demo and its theme picker, the 3D theme marquee and the nine-tab showcase, the theme marketplace section (it's Aeri's site; a link stays in section 6), the "Under the hood" beams diagram (its best notes move into section 5), the Ko-fi/Discord pills in the nav (they move to section 8 and the footer).

Reading order on a phone is the same; nothing is hidden on small screens except the nav anchors.

---

## 2. Sections: copy and layout

Copy is final unless marked *(draft)*. American English. Button labels are in **bold**. "Spin" is never "the app" in headlines.

### 0. Navigation

- Left: the app icon (`icon-192.png` shown at 28 px, or an inline SVG of the mark) and the word **Spin** in Inter Tight 700, 20 px.
- Center (≥ 900 px): `Turntable` `Sources` `Features` `Themes` `FAQ` in 15 px, `--text-2`, accent on hover and on the section in view (CSS `:target` is enough; no scroll-spy script).
- Right: **GitHub** (ghost pill, icon + word; no star count) and **Download** (red pill).
- Sticky, 64 px tall, `rgba(10,10,11,.8)` with `backdrop-filter: blur(12px)` and a hairline bottom border. No hide-on-scroll, no hamburger: on phones the anchors are dropped and only the mark, **GitHub** (icon only) and **Download** stay.

### 1. Hero (`#top`)

**Desktop (≥ 900 px):** two columns, 5/12 text and 7/12 record, vertically centered in a block ~620 px tall, section padding 96 px top / 64 px bottom. The record is a 640 px disc aligned to the right edge of the container (it may be let to bleed 80 px past the right edge of the viewport on wide screens: a record sliding out of its sleeve). No image loads here.

**Phone:** one column; eyebrow, headline, lede, buttons, meta, then the record at 360 px, centered, 24 px below.

- Eyebrow: `YOUTUBE MUSIC · BANDCAMP · TURNTABLE`
- H1: **Put a record on.** (two lines on desktop: "Put a / record on.")
- Lede: *Spin is a native desktop player for YouTube Music and Bandcamp, with a turntable to play them on. Written in Rust: a 14 MB download, about 130 MB while playing, and no browser inside.*
- Buttons: **Download for Windows** (the OS name filled in by the script; **Download** without it) · **See the turntable** (ghost, scrolls to `#turntable`)
- Meta line (14 px, dim): `Free and open source · GPL-3.0 · Windows, macOS and Linux`
- Release chip (above the H1, hidden until the release fetch succeeds): `v0.1.0 is out · Release notes →`

**The record** is drawn in CSS only (see §3.6): black disc with fine grooves (`repeating-radial-gradient`), a deep red label (`#C8102E`) with the wordmark in white in its upper half and `33⅓ · STEREO` in 10 px mono in its lower half (the type turns with the record, as a label does, and stays clear of the hole), a 1.6% spindle hole, two soft static reflections (`conic-gradient` on `::before`, not rotating), and a long soft shadow. It turns once every 1.8 s (33⅓ RPM) with `transform: rotate`, linear, forever. Under `prefers-reduced-motion` it does not turn. The reflections stay still while the grooves turn, as on the real platter in `turntable.rs` (`sheen`).

Why not a screenshot here: the first paint then has no image to wait for, the LCP is the headline, and the disc is the one piece of the page that moves. The real deck comes next, two scrolls down.

### 2. Proof strip

A full-width band directly under the hero (no section heading): four cells separated by hairlines, numbers in Inter Tight 700 at 40 px, tabular numerals, labels in 14 px dim. (Four, not five: a fifth cell orphans on a phone's 2×2 grid, and the theme count has its own section.)

| 14 MB | ~130 MB | 0 | 2 |
| --- | --- | --- | --- |
| to download | of memory while playing | frames drawn when idle | sources, one app |

Footnote (13 px, dim, below the band): *Memory and frames measured on Windows 11 with a song playing, on the Aeri release Spin is built from.* The numbers are typed in the HTML (no count-up script). If the BE agent measures Spin itself (`YTM_MEM` hook), replace the numbers and the footnote together.

**Phone:** 2×2. Numbers at 32 px.

### 3. The turntable (`#turntable`)

The hero feature. Section padding 128 px (72 on phone).

- Eyebrow: `THE TURNTABLE`
- H2: **Albums as LPs. Singles as 45s.** (a `<br>` after "LPs." so "45s." never stands alone)
- Lede: *Pick a record from the rack, drop it on the platter, press Start and lower the tonearm. Where the stylus lands is where the music starts.*

**Screenshot** (56 px below the lede): `img/app/turntable-1600.webp`, the Turntable page with an LP on the platter, motor on, stylus down, the rack's bins on the right (asset A2). 16:9, full container width (1200 px), in the window frame (§3.7). On phone, full width with 20 px gutters; the image is `sizes="(max-width: 1100px) 100vw, 1100px"`.

**Four callouts** in a row 40 px under the screenshot (2×2 on tablets, 1 column under 520 px). Each has a small mono key in `--lit`, an H3 and two lines:

| Key | H3 | Text |
| --- | --- | --- |
| `RACK` | Bins by genre | Records stand in bins the way they do in a store, sorted by genre. Search for one, or drag it onto the platter. Right-click a sleeve to see the cover. |
| `33⅓ · 45` | The right speed | An album is a 12″ LP at 33⅓ RPM, a single or an EP a 7″ at 45. Press the wrong button and it sounds like it; the strobe dots on the rim hold still at the right speed. |
| `TONEARM` | Drop the needle | Drag the arm by its head, or press Lower. Set it down mid-record and the music starts there; lift it, or stop the platter, and it pauses. |
| `PITCH ±8%` | A real fader | Slide it and the speed and the pitch move together, as on a deck. It is the app's speed setting, so it shows in the player bar too. |

**Vinyl collection** (96 px under the callouts): a 7/5 row, a grid of eight sleeves on the left (asset A6 cropped, or eight square covers from it), copy on the right. On phone the copy comes first, then the sleeves in a 4×2 grid.

- Eyebrow: `VINYL COLLECTION`
- H3 (at H2 size on desktop, 28 px): **Keep the records you come back to.**
- Text: *Add a record from the turntable and it joins your collection, YouTube Music's and Bandcamp's side by side, kept on your computer in Settings › Account. A click puts it back on the deck.*

### 4. Two sources (`#sources`)

- Eyebrow: `TWO SOURCES`
- H2: **YouTube Music and Bandcamp, one switch apart.**
- Lede: *The button beside your account picture flips the whole app between them. Same player, same turntable, same themes.*

**Desktop:** two equal cards with a 72 px round "switch" between them (the real switch's two marks, cropped from the app at 2×: asset A5, or drawn inline as two small SVGs: a play triangle in a red disc, a slanted band in Bandcamp blue `#1DA0C3`). Each card: H3, a 16:10 screenshot, three bullets.

| YouTube Music | Bandcamp |
| --- | --- |
| `img/app/home-1600.webp` (asset A4) | `img/app/bandcamp-1600.webp` (asset A3) |
| Your feed, library, likes, playlists and history when you sign in. | Best sellers by format: digital, vinyl, compact discs, cassettes. |
| Uploads, downloads, song radio, Smart shuffle. | Search, artists' releases and Bandcamp Radio's shows. |
| 256 kbps Opus with Premium, about 130 kbps without. | No account needed. Plays where the artist lets the page play. |

**Note card** under the pair (full width, `--surface`):

- H3: **Bandcamp as a source**
- Text: *Songs you play from YouTube Music come from Bandcamp when it has them, and from YouTube when it doesn't. Turn it off, reorder it or add sources of your own in Settings › Playback › Sources.*
- Small print: *Bandcamp songs play as the 128 kbps MP3 its pages stream. Likes, playlists, song radio and downloads are YouTube Music's, so they aren't offered for Bandcamp's songs.*

**Phone:** YouTube Music card, the switch centered, Bandcamp card, note card.

### 5. Light and fast (`#light`)

**Desktop:** 5/7 split: copy left, the table right, then three note cards in a row, then the footnote. **Phone:** copy, table (the table keeps four columns; the first column wraps), cards stacked.

- Eyebrow: `LIGHT AND FAST`
- H2: **No browser inside.**
- Lede: *Most desktop music apps are the website in a hidden browser. Spin draws every pixel itself, so it starts quickly, stays small and leaves your memory for everything else.*

Table (from `README.md` "Why Spin", unchanged):

| | Spin | YouTube Music in Chrome | Pear Desktop |
| --- | --- | --- | --- |
| Memory while playing | **~130 MB** | 496 MB | 638 MB |
| Download (Windows) | **11 MB** | – | 107 MB |
| Installed size | **36 MB** | – | 397 MB |
| Browser inside | **No** | Yes | Yes |

The row labels are shortened from the README's so the four columns fit a 390 px phone without horizontal scrolling; the numbers are unchanged.

Three cards:

| H3 | Text |
| --- | --- |
| Nothing moves, nothing draws | Browsing runs at 15 fps and Now playing at 30. When the window is idle, no frames are drawn at all. |
| The next song is already there | It's loaded ahead, so skips are instant, and a song starts playing before its download finishes. |
| One native executable | egui on OpenGL for the interface, rodio and Symphonia for audio, Rust from end to end. |

Footnote: *Measured on one Windows 11 PC: Aeri 0.3.0, which Spin is built from, Chrome 155 with one tab, and Pear Desktop 3.12.0.*

Note on the two download numbers: the hero says 14 MB (the current site's figure) and the table says 11 MB (the README's, Windows installer, Aeri 0.3.0). Until the first Spin release exists, use **14 MB** in the hero and strip and keep the README table as is; when a release exists, the download section shows the real file size from the API, and the hero/strip number should be set to that, rounded up.

### 6. Lyrics and looks (`#themes`)

- Eyebrow: `LYRICS AND LOOKS`
- H2: **Words as they're sung. Thirty ways to see them.**

**Desktop:** two equal cards. **Phone:** stacked.

Left card:
- H3: **Synced lyrics**
- Text: *Word by word, drawn the way the Better Lyrics extension draws them, with romanization and a translation under every line for Japanese, Korean, Chinese and other lyrics. Click a line to jump there.*
- Screenshot: `img/app/jp-1600.webp` (reused; no branding is visible in Now playing).

Right card:
- H3: **30 themes**
- Text: *27 rebuilt from the Better Lyrics community themes, each one credited, plus Spin, Classic and Fluent. Every theme restyles the whole app, in light or dark, with any color and any installed font.*
- A 3×2 grid of theme thumbnails from `img/themes/` (480×300 each, reused): `spinning-record`, `recover-theme`, `apple-music`, `burn`, `material3` (use `expressive` if there is no material3 thumbnail), `spotlight`. Each has a `title` with the theme's name and creator.
- Link line: *Browse and make themes on Aeri's [theme marketplace](https://themes.aerimusic.app/).* (It is Aeri's site; the app's Settings › Themes uses it, per `PRIVACY.md`.)

### 7. Everything else (`#features`)

- Eyebrow: `EVERYTHING ELSE`
- H2: **The rest of a good player.**

Nine cards, 3 columns (2 on tablets, 1 on phones), each an icon tile (24 px Lucide-style inline SVG, stroke 1.75), an H3 and one or two sentences:

| H3 | Text |
| --- | --- |
| Listen together | Up to 16 people hear the same song at the same moment. Share a code or a link; the host decides who can add songs or control playback. |
| Transfer from Spotify | Playlists and Liked Songs move to YouTube Music in the background. Spin asks when it isn't sure about a match. |
| Downloads | Any song as a tagged .m4a or .opus with its cover art and lyrics, at the best quality your account gets. Downloaded songs play offline. |
| Mini player | Shrink the window to a strip with the song and controls (Ctrl+M), or a pill that sits in a screen corner. |
| Part of your desktop | Media keys and system media controls, close to tray, Discord Rich Presence, Last.fm and ListenBrainz scrobbling. |
| Sound | A 10-band equalizer, volume normalization, crossfade and gapless playback, reverb from a room to a hall, transpose. |
| Your speakers | Play on AirPlay and Chromecast speakers on your network. |
| 21 languages | The interface in your language, and song titles, shelves and charts that can follow your language and country. |
| Skips the talking | SponsorBlock marks skits and sponsor breaks in music videos; Spin jumps over them, and plays a music video as its album recording. |

### 8. Built on Aeri · Privacy (`#aeri`)

- Eyebrow: `BUILT ON AERI`
- H2: **A fork, and glad of it.**

Two cards side by side (stacked on phone):

Left:
- H3: **Where Spin comes from**
- Text: *Spin is a fork of Aeri, the YouTube Music client by grapedjuice and its contributors, with Bandcamp, a turntable and its own look added. It's a separate project, not an official Aeri release, and it's GPL-3.0 like Aeri. Aeri was once called ytm-rs; Spin's command and some of its file names still use that name.*
- Buttons (small ghost pills): **Aeri on GitHub** → `https://github.com/grapedjuice/ytm-rs` · **Support Aeri on Ko-fi** → `https://ko-fi.com/grapedjuice` · **Discord** → `https://discord.gg/wj9ycNgHV6`

Right:
- H3: **Collects nothing**
- Text: *Spin has no accounts of its own and sends no analytics, telemetry or crash reports. It talks only to the services a feature needs, and your sign-in stays on your computer, in Credential Manager, the Keychain or your keyring. Every service it contacts, and why, is listed on the privacy page.*
- Button: **Read the privacy page** → `https://github.com/chanurholis/spin/blob/main/PRIVACY.md`

### 9. Download (`#download`)

Centered. The app icon at 96 px above the heading.

- Eyebrow: `DOWNLOAD`
- H2: **Get Spin**
- Version line: `v0.1.0 · December 23, 2026 · ` (hidden until a release is known) + `Free and open source`

Three platform cards (max 900 px wide, equal; stacked on phone), the visitor's own first and outlined in red:

| Windows | macOS | Linux |
| --- | --- | --- |
| Installer · x64 and ARM | Disk image · 11 or later | .deb, .rpm, Arch, AppImage |

All three link to `https://github.com/chanurholis/spin/releases`. With a release known, the Windows and macOS cards link to the file and show its size (`12.3 MB`), as the current script does.

Line under the cards:
- Default (before the fetch, without JS, or on any error): *Downloads come from GitHub Releases. Every platform also has a portable download, and Spin updates itself on all of them.*
- When the API answers 404 (no release yet): *No release yet. Build from source in a few minutes, or watch the repository to hear when the first one lands.* with **Build from source** → `https://github.com/chanurholis/spin#building-from-source` and **Watch on GitHub** → `https://github.com/chanurholis/spin`.

The Linux one-liner block stays (copy button, `ui-monospace`):

```
curl -fsSL https://raw.githubusercontent.com/chanurholis/spin/main/linux/install.sh | sh
```

with the line *Installs for your user in `~/.local/lib/ytm-rs`, with a `ytm-rs` command and an app menu entry.* Note for the FE: that script downloads from the release, so it also fails until the first release; keep the block but the "No release yet" line above covers it.

The "support on Ko-fi" box of the current download section is gone (it lives in section 8).

### 10. FAQ (`#faq`)

Centered heading, a 760 px list of `<details>`, the first open. Eyebrow `FAQ`, H2 **Questions, answered.**

1. **Is Spin free?** Yes. Spin is free and open source under the GPL-3.0 license. The app has no ads, accounts or paid tiers of its own.
2. **Is this the same app as Aeri?** Spin is a fork of Aeri, which was once called ytm-rs, and adds Bandcamp, a turntable and its own look. It isn't an official Aeri release. The command and some file names still say ytm-rs, so settings and sign-ins carry over.
3. **Do I need YouTube Premium or a Bandcamp account?** Neither. You can browse, search and play without signing in to anything. Signing in to Google unlocks your feed, library, likes and history; with Premium, Premium-only songs play and everything plays at 256 kbps. Bandcamp needs no account, and plays what its pages let anyone play.
4. **What can the turntable play?** Albums, singles and EPs from either source: an album as a 12″ LP at 33⅓ RPM, a single or an EP as a 7″ at 45. Songs, playlists and artists don't go on the platter. The pitch fader is the app's speed setting, so it's back at 0 each time Spin starts.
5. **Where is my vinyl collection kept?** On your computer, in the app's settings, under Settings › Account. It's never sent anywhere, and it stays when you sign out.
6. **Does it run on macOS or Linux?** Yes. Every release has a Windows installer, a macOS disk image for Apple silicon and Intel (macOS 11 or later), and Linux builds: a one-line installer, .deb, .rpm, Arch package and AppImage. Each platform also has a portable download. The macOS app isn't notarized yet, so the first time, right-click it and choose Open.
7. **Where do the lyrics come from?** From every source the Better Lyrics extension uses: Better Lyrics, Unison, LRCLib and others, the next taking over when one has nothing. Romanization and translations come with the lyrics when they include them, otherwise from Unison or Google Translate.
8. **How does it update?** The installed app checks this repository's releases, downloads a new version in the background and installs it when you close the app. Choose Restart to update to do it right away, or turn updates off in Settings › About › Updates.

The JSON-LD `FAQPage` block in `<head>` must carry the same eight questions.

### 11. Footer

Hairline top border, 48 px padding, 14 px dim text.

- Left: the mark, **Spin** · *Put a record on.*
- Links: GitHub · Releases · Privacy · Aeri · Discord · Ko-fi · GPL-3.0
- Fine print: *Spin is an independent, unofficial client. It isn't affiliated with or endorsed by YouTube, Google or Bandcamp. Themes are adapted from the Better Lyrics theme store, with credit to each creator. Album art in screenshots belongs to its owners.*

### `<head>` and metadata

- `<title>`: `Spin: YouTube Music and Bandcamp in a native desktop app, with a turntable`
- `description`: `Spin is a free, open-source desktop player for YouTube Music and Bandcamp, written in Rust for Windows, macOS and Linux. A 14 MB download with a turntable, synced lyrics, 30 themes and no browser inside.`
- OG/Twitter title: `Spin: put a record on.` · OG image: a new `og.png` (asset A1); the current one shows Aeri's ghost and name.
- `theme-color`: `#0a0a0b`. Update `site.webmanifest` (`description`, colors) and `sitemap.xml` (the three image URLs → `turntable-1600`, `bandcamp-1600`, `jp-1600`).
- JSON-LD `SoftwareApplication`: description mentions Bandcamp and the turntable; `screenshot` list as above; `author` stays grapedjuice with Spin's repository in `sameAs` (or add the fork's maintainer if they want to be named; don't invent a name).
- Canonical URL: the page still says `https://aerimusic.app/`, Aeri's domain. Leave it for the FE/BE to confirm the fork's domain; don't publish a canonical to a site the fork doesn't own.

---

## 3. Visual system

### 3.1 Color tokens

| Token | Value | Use |
| --- | --- | --- |
| `--bg` | `#0A0A0B` | Page. Neutral black (vinyl), not the current warm `#0b0707`. |
| `--bg-2` | `#0E0E10` | Alternate section band (proof strip, download). |
| `--surface` | `#121214` | Cards. |
| `--surface-2` | `#1A1A1E` | Icon tiles, the switch, code blocks (the platter mat's color in `turntable.rs`). |
| `--line` | `rgba(255,255,255,.08)` | Hairlines, card borders. |
| `--line-strong` | `rgba(255,255,255,.14)` | Window-frame border, hover borders. |
| `--text` | `#F2F0EE` | Headlines, body. 16:1 on `--bg`. |
| `--text-2` | `#B8B6B4` | Nav links, table cells. |
| `--dim` | `#8E8E95` | Ledes, captions, footnotes. 5.3:1 on `--bg` (AA). |
| `--red` | `#D7263D` | The brand accent: primary buttons, eyebrows, the active platform outline, links on hover. 4.6:1 on `--bg`: fine for buttons and ≥ 18 px text, not for small body text. |
| `--red-hover` | `#E2384E` | Primary button hover. |
| `--red-soft` | `rgba(215,38,61,.14)` | Focus rings' halo, the release chip background. |
| `--lit` | `#FF5A4A` | Tiny "on" indicators only (the callout keys, the chip dot): the deck's lit strobe color. |
| `--label` | `#C8102E` | The record label in the hero (a touch deeper than the accent, so the big disc doesn't shout). |

White text on `--red` buttons: 4.9:1, AA. Focus: 2 px `--red` outline with 2 px offset on every interactive element.

### 3.2 Type

- Display and headings: **Inter Tight** 700, `letter-spacing: -0.03em` (H1) / `-0.025em` (H2) / `-0.01em` (H3).
- Body: **Inter** 400, 500 (labels), 600 (buttons, summaries).
- Code and the callout keys: `ui-monospace, SFMono-Regular, Menlo, Consolas, monospace` (no JetBrains Mono request).
- Loaded with one Google Fonts `<link>` (`Inter+Tight:wght@700&family=Inter:wght@400;500;600&display=swap`) after `preconnect`; fallback `system-ui, -apple-system, "Segoe UI", Roboto, sans-serif`. Drop the Noto Sans JP subset request (no Japanese headline remains; the lyrics screenshot is an image).
- Numerals in the proof strip and the table: `font-variant-numeric: tabular-nums`.

Scale (desktop / phone, px; line-height):

| Role | Desktop | Phone | Line | Notes |
| --- | --- | --- | --- | --- |
| H1 | 72 (`clamp(44px, 6vw, 80px)`) | 44 | 1.0 | |
| H2 | 44 | 32 | 1.08 | `max-width: 24ch` |
| H3 | 22 | 20 | 1.2 | 28 for the collection heading |
| Stat | 40 | 32 | 1.0 | Inter Tight |
| Lede | 20 | 17 | 1.5 | `--dim`, `max-width: 52ch` |
| Body | 17 | 16 | 1.55 | |
| Small | 14 | 13 | 1.5 | captions, bullets in cards |
| Eyebrow | 12 | 12 | 1 | uppercase, `.14em` tracking, `--red`, 600 |
| Nav | 15 | – | | |
| Code | 14 | 13 | 1.6 | |

### 3.3 Spacing and grid

- Base 8 px. Container `max-width: 1200px`, gutters 32 px (20 px on phones). 12 columns, 24 px gap (16 on phones).
- Section padding 128 px top and bottom (72 on phones). Heading block to content: 56 px (40). Card padding 28 px (22). Rows inside a section: 40 px; sub-blocks (the collection row): 96 px.
- Radii: cards 20, screenshots/window frames 14, buttons 12, pills/chips 999, theme thumbnails 8, sleeves 6.
- Buttons: 52 px tall (`.btn--lg`), 38 px (`.btn--sm`), padding 0 24 / 0 16.
- Breakpoints: 520 (callouts and cards to one column), 720 (type scale and gutters change), 900 (two-column layouts collapse; nav anchors hide), 1100 (image `sizes`).

### 3.4 Surfaces and depth

- Cards: `--surface` fill, 1 px `--line` border, no shadow. Hover (linked cards only): border → `--line-strong`, 150 ms.
- Window frame for screenshots: 14 px radius, 1 px `--line-strong` border, a 28 px title bar in `#1B1B1F` with three 10 px dots in `--surface-2` (not traffic-light colors), and `box-shadow: 0 40px 80px rgba(0,0,0,.6)`. Images keep `width`/`height` attributes.
- The record (hero): `box-shadow: 0 60px 120px rgba(0,0,0,.7)` plus `inset 0 0 0 1px rgba(255,255,255,.06)` for the edge.
- No gradients on backgrounds except a single very soft radial red wash behind the hero text column: `radial-gradient(60% 50% at 20% 40%, rgba(215,38,61,.10), transparent 70%)`. Nothing else is tinted.
- No film grain overlay, no noise texture.

### 3.5 Iconography

- The mark: `icon-192.png` at 28 px in the nav and footer, `icon-512.png` at 96 px in the download section (already on disk). An inline SVG of the mark is welcome if it is traced from `assets/icon/icon.png` faithfully (red disc, three white blades, a center hole); don't redraw it loosely.
- Feature icons: inline SVG, 24 px, 1.75 stroke, `currentColor` in `--text-2`, on a 36 px `--surface-2` tile. Use the same shapes the current page has where they fit (home, download, display, refresh…).
- Platform icons: the three inline SVGs already in `index.html`.

### 3.6 Motion rules

- One continuous animation on the whole page: the hero record, `rotate(360deg)` every **1.8 s**, linear, infinite (33⅓ RPM). Only `transform`, so it stays on the compositor. Its reflections (`::before`) are a sibling layer that does not rotate.
- Hover and focus transitions: 150 ms, `cubic-bezier(.2,.7,.2,1)`, on color, border-color, background and a 2 px `translateY` for cards at most. Nothing follows the pointer; no glow.
- Scroll: `html { scroll-behavior: smooth }` for the anchors. No scroll library, no parallax, no tilt, no hide-on-scroll nav, no count-up.
- Reveal on scroll: none by default. If wanted, CSS-only: `@supports (animation-timeline: view())` fade-up 12 px over 400 ms with `animation-range: entry 0% entry 30%`; browsers without it show everything at once. No IntersectionObserver.
- `@media (prefers-reduced-motion: reduce)`: the record does not turn, `scroll-behavior: auto`, every transition and animation duration `0.01ms`.
- The `<details>` FAQ opens without animation.

### 3.7 Imagery rules

- Screenshots come from the Spin build, never from the inherited Aeri set when a sidebar or any wordmark is visible (see §4). Window size 1600×1000 for 16:10 shots and 1600×900 for 16:9, the default Spin theme, dark mode, signed out (no personal data, no account picture), Explore/Home content as it comes.
- Two sizes each: `-800.webp` and `-1600.webp`, `srcset` with those two, `sizes="(max-width: 1100px) 100vw, 1100px"` (full width) or `"(max-width: 900px) 92vw, 580px"` (half width). Quality 80. No 3200 variants.
- Every `<img>` below the hero: `loading="lazy" decoding="async"` with `width`/`height`. There is no image above the fold.
- Album art in shots is whatever the signed-out Home shows; the footer keeps the ownership line.

---

## 4. Assets

Make them under `/tmp/claude-1000/s/168945363551/scratchpad/<role>/` and copy the finished WebP files into `site/img/app/`. Run the app only with `YTM_DATA_DIR` set to a scratch profile, `YTM_BACKGROUND=1 YTM_MUTE=1`, and a script that ends with `q`. `$BIN` is `/tmp/claude-1000/s/168945363551/scratchpad/target/release/ytm-rs`; `$P` is the scratch profile folder; `$OUT` the shot folder. WebP conversion: `magick in.png -resize 1600x -quality 80 out-1600.webp` and `-resize 800x` for the small one (ImageMagick is in the Nix store at `/nix/store/xha2plgm4ydh0y1f7kjq36x0q22rdqa1-imagemagick-7.1.2-36/bin/magick`; `cwebp` works too).

Finding click coordinates: take a first shot with only `YTM_SCRIPT="6:s:look;7:q"` and `YTM_SCRIPT_DIR=$OUT`, read `look.png`, and write the clicks from what you see. Steps are listed above `dev_script` in `src/ui/dev.rs` (`c:x,y` click, `d:x,y`/`u:x,y` drag, `t:text`, `k:enter`, `w:n` scroll, `s:name` save, `q` quit; seconds count from the first frame).

| # | File | What | How |
| --- | --- | --- | --- |
| A1 | `site/og.png` 1200×630 | The hero as a card: dark bg, the record on the right, "Put a record on." and the lede on the left, the mark top-left. | Easiest: once the page exists, `firefox --headless --screenshot og.png --window-size=1200,630 http://127.0.0.1:<port>/` with a `?og` query that hides the nav and chip (one CSS rule), then crop. Or compose with ImageMagick from the mark, the wordmark and a rendered record. Replaces the current Aeri one. |
| A2 | `img/app/turntable-{800,1600}.webp` 16:9 | Turntable page, LP on the platter, motor on, stylus down, rack on the right. | `YTM_SIZE=1600x900 YTM_PAGE=turntable YTM_SCRIPT_DIR=$OUT YTM_SCRIPT="8:s:look;9:q" $BIN` to see the rack (it needs the network: YouTube Explore's genres, signed out). Then `…YTM_SCRIPT="8:c:<a sleeve in a bin>;10:c:<START · STOP>;11:c:<Lower>;16:s:turntable;17:q"`. The stylus takes a second to lower; shoot at ≥ 4 s after `Lower`. If the rack is empty (no network), fall back to A2b. |
| A2b | `img/app/deck-{800,1600}.webp` | The deck with placeholder records and two bins, rendered without a window (no album art, no covers). | `YTM_SHOT=$OUT/deck.png` + the Nix command with `cargo test --locked deck_png -- --ignored`. 1240×600; crop to the deck for a tight 16:9 if used as the hero's second image. |
| A3 | `img/app/bandcamp-{800,1600}.webp` 16:10 | Bandcamp Home with the format chips and the switch showing Bandcamp's mark. | Run once with `YTM_SIZE=1600x1000 YTM_PAGE=home YTM_SCRIPT="8:s:look;9:q"`, find the switch (the round button left of the account button, top right), then `YTM_SCRIPT="8:c:<switch>;14:s:bandcamp;15:q"`. The side is saved in the profile (`bandcamp` key), so later runs with the same `$P` start on Bandcamp. |
| A4 | `img/app/home-{800,1600}.webp` 16:10 | YouTube Music Home with the Spin sidebar, signed out. | `YTM_SIZE=1600x1000 YTM_PAGE=home YTM_SCRIPT="10:s:home;11:q"` on a profile that is on YouTube Music's side. Replaces `home-tall-*` (Aeri branding). |
| A5 | `img/switch-yt.png`, `img/switch-bc.png` (≈ 96×96) or inline SVG | The two faces of the source switch for section 4. | Crop from A3/A4 at 2× (`magick home.png -crop 48x48+X+Y -resize 200%`), or draw: a `#FF0033` disc with a white play triangle; a `#1DA0C3` slanted band on a `--surface-2` disc (both in `src/ui/bandcamp.rs::switch`). |
| A6 | `img/app/collection-{800,1600}.webp` or 8 square crops | The vinyl collection in Settings › Account with records from both sources. | On the turntable, put a record on the deck and click **Add to collection** for 6–8 records (one run per record, or several clicks in one script); switch sides and add a few Bandcamp ones. Then `YTM_PAGE=settings` and scroll (`w:n`) to Account, `s:collection`. Crop the sleeves grid. If time is short, section 3's sleeves can be eight square crops of the rack from A2. |
| A7 | reuse `img/app/jp-{800,1600}.webp` | Synced lyrics with romanization and translation. | Already on disk; no branding visible. |
| A8 | reuse `img/themes/*.webp` (six) | Theme thumbnails. | Already on disk (480×300). |
| A9 | reuse `icon-192.png`, `icon-512.png`, favicons, `apple-touch-icon.png` | The mark. | Already Spin's. |
| A10 (optional) | `img/app/jam-{385,770}.webp` | Listen together page. | Only if the features grid gets images later; the current one says "on their own Aeri" in its copy and must not be reused. `YTM_PAGE=jam`. |

Not needed any more (delete from `site/img/app/`): all `*-3200.webp` (11 files, ~30 MB), `home-tall-*`, `jam-*`, `transfer-*`, `marketplace-*`, and the Now playing shots the page no longer uses (`apple-music*`, `burn*`, `colorful-vocals*`, `expressive*`, `material3*`, `now-playing*`, `recover*`, `spinning-record*`, `spotlight*`), unless the FE keeps one of them for section 6; `jp-*` stays. `site/badge/` is unused by the page and can go too.

---

## 5. Performance budget

Measured as transferred bytes on a cold load at 1440×900, with the fonts' CDN counted.

| Item | Budget | How |
| --- | --- | --- |
| HTML | ≤ 32 KB | One document, no inlined SVG sprites beyond the ~15 icons. |
| CSS | ≤ 16 KB | One `styles.css`, custom properties, no resets beyond `box-sizing`. The jam pages reuse `.btn`, `.btn--ghost`, `.btn--lg`, `.btn--primary`, `.eyebrow`, `.lede`, `.card`, `.stat`, `.stats`, `.stats__grid`, `.wrap` and a few more (see `site/jam/index.html`, `site/jam/stats/index.html`); keep those class names working or give the jam pages their own small stylesheet. |
| JS | ≤ 5 KB | One `main.js`, `defer`, doing only: the OS label and card outline, the release fetch (version chip, file links, sizes, the no-release line), the copy button. No library. |
| Fonts | ≤ 60 KB | One Google Fonts CSS request, three weights, `display=swap`. |
| Above the fold | 0 images | The record is CSS. Nav icon ≤ 5 KB (a 56 px PNG or the inline SVG). |
| Images, whole page, desktop | ≤ 1.6 MB | Six screenshots at 1600 w, q80 (~250 KB each), six thumbnails (~30 KB each), icon-512 (100 KB; or serve a 192 px version at 96 px and delete the 512 from the page). |
| Images, phone | ≤ 800 KB | The 800 w variants via `srcset`. |
| First view total (desktop) | ≤ 200 KB | HTML + CSS + JS + fonts + favicon. |
| Whole page total | ≤ 2 MB desktop, ≤ 1 MB phone | |
| Requests | ≤ 25 | |
| LCP | the H1 text, < 1.5 s on a 4G profile | No image, no blocking script, fonts swap. |
| CLS | 0 | Every image has `width`/`height`; the release chip and version line are `hidden` and sized by their row when shown, not inserted above the H1 after paint (reserve a 32 px row). |
| Main-thread work | < 100 ms at load | No canvas, no WebGL, no scroll handlers. |
| Repaints at rest | only the record's compositor layer | Check in the browser's paint flashing: nothing else should flash while idle. |

Render-blocking: only `styles.css` (small) and the fonts CSS (async by nature with `display=swap`; add `media="print" onload="this.media='all'"` only if the audit shows it blocking). Scripts are `defer`. No `preload` is needed once the hero has no image.

---

## 6. Keep / remove in `site/`

**Keep (and update):**
- `index.html`: the document skeleton, `<head>` meta pattern, skip link, JSON-LD (edited to §2), the platform SVGs, the FAQ `<details>` pattern, the copy button, the Linux block, the OS-detection and release-fetch logic in `main.js` (trimmed to ≤ 5 KB, with the 404 branch added).
- `styles.css`: the token/button/card/eyebrow/lede/FAQ patterns (rewritten to §3; class names the jam pages use stay).
- `404.html`, `robots.txt`, `sitemap.xml` (images updated), `site.webmanifest` (description/colors updated), `favicon.ico`, `favicon-32.png`, `apple-touch-icon.png`, `icon-192.png`, `icon-512.png`.
- `jam/` entirely (it is how `aeri://` jam links land; it must keep working after the CSS rewrite).
- `img/themes/` (six used; the rest can stay or go), `img/app/jp-{800,1600}.webp`.

**Remove:**
- `vendor/lenis.css`, `vendor/lenis.min.js` and the `<link>`/`<script>` for them; everything in `main.js` tied to Lenis, `data-scrollframe`, `data-device` (tilt), `data-warp` (WebGL hero and player backgrounds), `data-glow`, `data-beams`, `data-tick` (count-up), the karaoke headline (`.kline`/`.kw`), the lyrics demo (`data-player`, `data-lyrics`, `data-cover`, `data-progress`, `data-style`, the Sakura lyrics and theme numbers), `data-showcase` tabs, the stars fetch and `data-stars`, the hamburger if any.
- Sections: the bento + rows, "Synced lyrics" demo, the marquee and showcase, "Theme marketplace", "Under the hood", the Ko-fi box in Download; the Ko-fi and Discord pills in the nav.
- `<link>`s for Noto Sans JP and JetBrains Mono; the `preload` of the hero image; `.hero__grain`.
- `og.png` (replaced by A1), the image files listed at the end of §4, `badge/`.
- In `styles.css`: `.marquee3d*`, `.showcase*`, `.player*`, `.lyr*`, `.themepick`, `.beams*`, `.node*`, `.notes`/`.note` (unless reused for §5's cards), `.scrollframe*`, `.device*`, `.hero__bg`, `.hero__grain`, `.chip` (keep only if the release chip uses it), the 21st.dev port comments.

---

## 7. Facts behind the copy

| Claim | Source |
| --- | --- |
| ~130 MB memory while playing, 0 frames when idle, 15/30 fps | `README.md` "Why Spin" and the current site's engine notes (Aeri 0.3.0 measurement, Windows 11). |
| 14 MB download | Current site hero/meta (Aeri). README's table says 11 MB (Windows installer, Aeri 0.3.0). See §2.5 for how to reconcile once a Spin release exists. |
| 11 / 36 MB, 496 / 638 MB, 107 / 397 MB, Chrome 155, Pear 3.12.0 | `README.md` "Why Spin" table and its footnote. |
| Two sources; the switch by the account picture; Bandcamp Home formats, search, artists' releases, Radio; no account | `README.md` "What Spin adds"; `src/ui/bandcamp.rs` (`switch`, `home`, `search`, `artist`, `radio`; `Format::ALL` in `src/sources/bandcamp.rs`). |
| Bandcamp as an audio source, Settings › Playback › Sources | `README.md`; `src/sources/bandcamp.rs` header; `locales/en-US/settings.ftl` (`settings-sources*`). |
| 128 kbps MP3 from Bandcamp; likes/playlists/radio/downloads not offered | `README.md` Notes; `src/sources/bandcamp.rs` (`mp3-128`); `src/ui/bandcamp.rs::youtube_only`. |
| 12″ LP at 33⅓, 7″ at 45; rack bins by genre; search; drag or click; Start; tonearm drag or Lower; where the stylus lands is where it starts; lift or stop pauses; pitch ±8%; speed and pitch together; strobe dots; right-click for the cover; speed shown in the player bar | `src/ui/turntable.rs` header, `PITCH`, `Record::of`, `deck_ui`, `tonearm`, `pitch_fader`, `status`, `rack`, `bin`; `locales/en-US/bandcamp.ftl` (`turntable-*`). The pitch is the app's speed setting (`CLAUDE.md`, `heard`). |
| Vinyl collection in Settings › Account, stored locally, both sources shown apart, click puts it on the deck | `src/ui/turntable.rs::collection`, `Deck::with_collection`/`collection_json` (saved in the app's settings); `README.md`. |
| 30 themes = 27 community + Spin, Classic, Fluent; light/dark; any color; any installed font; marketplace is Aeri's | `README.md` Features; `assets/themes/presets/` (30 files, `aeri.json` named "Spin"); `PRIVACY.md`. |
| Lyrics sources, romanization, translation, click to jump | `README.md`; current site FAQ. |
| Listen together up to 16, host rules | `README.md`. |
| Spotify transfer, downloads (.m4a/.opus, tags, cover, lyrics, offline), mini player (Ctrl+M, corner pill), media keys/tray/Discord/Last.fm/ListenBrainz, 10-band EQ, normalization, crossfade, gapless, reverb, transpose, AirPlay and Chromecast, 21 languages, SponsorBlock, music video as album recording | `README.md` Features; `locales/en-US/settings.ftl` (`settings-reverb*`, `settings-local-network-desc`). |
| 256 kbps Opus with Premium, ~130 without; no sign-in needed | `README.md` Features and Notes. |
| Fork of Aeri by grapedjuice; GPL-3.0; ytm-rs names; not an official Aeri release | `README.md` note and License; `CLAUDE.md`. |
| Collects nothing; no analytics/telemetry/crash reports; sign-in in the system keychain; services listed | `PRIVACY.md`. |
| Updates from this repository's releases; Settings › About › Updates; Restart to update | `README.md` "What Spin adds" and Installation. |
| macOS 11+, not notarized; Linux formats; portable builds; Linux one-liner path | `README.md` Installation. |
| No releases yet | `https://github.com/chanurholis/spin/releases` is empty at the time of writing; the page must read well on a 404 from `/releases/latest`. |

Things the page deliberately does not say: "zero latency", any CPU percentage, any startup time (none measured), "lossless", "faster than X" beyond the table, Chromecast for Bandcamp (untested), that Bandcamp songs can be downloaded or liked.

---

## 8. Wireframe

`/tmp/claude-1000/s/168945363551/scratchpad/uiux/wireframe.html` is a static, library-free wireframe of the whole page with the tokens above, gray placeholders where screenshots go, and the CSS record, to settle proportions at 1440 and 390 wide. Screenshots of it are beside it: `wireframe-desktop.png` (1440×900, the fold), `wireframe-phone.png` (390×844), `wireframe-desktop-full.png` (1440×5600) and `wireframe-phone-full.png` (390×9000). The inherited page is captured the same way as `current-desktop.png` and `current-phone.png`.

The system `firefox` on this machine is a Snap stub that only prints an install hint. A working one is in the Nix store: `/nix/store/ril6jyprc7qq8haavdfcgyp4s6si5y5x-firefox-153.9.0esr/bin/firefox-esr` (fetched with `nix build nixpkgs#firefox-esr`). It screenshots with `MOZ_HEADLESS=1 HOME=<a fresh folder> firefox-esr --headless --screenshot out.png --window-size=1440,900 http://127.0.0.1:<port>/` (don't pass `--profile`: it hangs). A tall `--window-size` (1440,5600) captures the whole page.
