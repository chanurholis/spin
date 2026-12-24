/* Spin's site: the visitor's platform, the latest release, the copy button. Nothing else. */
(() => {
  const $$ = (s) => document.querySelectorAll(s);

  // Count download clicks in Google Analytics, by platform.
  $$("[data-os]").forEach((a) => a.addEventListener("click", () => {
    if (window.gtag) gtag("event", "download_click", { platform: a.dataset.os, link_url: a.href });
  }));

  $$("[data-copy]").forEach((btn) => btn.addEventListener("click", async () => {
    try { await navigator.clipboard.writeText(document.querySelector(btn.dataset.copy).textContent); btn.textContent = "Copied"; }
    catch { btn.textContent = "Select and copy"; }
    setTimeout(() => (btn.textContent = "Copy"), 1800);
  }));

  // The visitor's own platform leads: the hero button names it and its card comes first, outlined.
  const ua = navigator.userAgentData?.platform || navigator.platform || navigator.userAgent;
  const os = /iPhone|iPad|Android/i.test(navigator.userAgent) ? null : /mac/i.test(ua) ? "macos" : /win/i.test(ua) ? "windows" : /linux|x11/i.test(ua) ? "linux" : null;
  if (os) {
    $$("[data-os-label]").forEach((el) => (el.textContent = `Download for ${{ windows: "Windows", macos: "macOS", linux: "Linux" }[os]}`));
    $$(`[data-os="${os}"]`).forEach((el) => { el.classList.add("is-yours"); el.parentNode.prepend(el); });
  }

  // The latest release: version chip and line, file links and sizes. A 404 means there is
  // none yet, and the page says so; any other failure leaves the page as it is.
  const show = (rel) => {
    if (rel === 404) { $$("[data-default]").forEach((el) => (el.hidden = true)); $$("[data-norelease]").forEach((el) => (el.hidden = false)); return; }
    if (!rel || !rel.tag_name) return;
    const d = rel.published_at ? new Date(rel.published_at) : null;
    const date = d && !isNaN(d) ? d.toLocaleDateString("en-US", { month: "long", day: "numeric", year: "numeric" }) : "";
    $$("[data-version]").forEach((el) => (el.textContent = rel.tag_name));
    $$("[data-date]").forEach((el) => (el.textContent = date));
    $$("[data-date-wrap]").forEach((el) => (el.hidden = !date));
    $$("[data-rel]").forEach((el) => (el.hidden = false));
    const assets = rel.assets || [];
    const find = (re) => { const hits = assets.filter((a) => re.test(a.name)); return hits.find((a) => a.name.startsWith("spin")) || hits[0]; };
    const file = (os, f) => {
      if (!f) return;
      $$(`[data-os="${os}"]`).forEach((a) => (a.href = f.browser_download_url));
      $$(`[data-size="${os}"]`).forEach((el) => (el.textContent = `${(f.size / 1048576).toFixed(1)} MB`));
    };
    // Macs default to Apple silicon, Windows to x64; Chromium reports the CPU and corrects it.
    // Linux downloads the AppImage, the one file that runs anywhere; the installer
    // tarball stands in if a release has no AppImage. Other formats (.deb, .rpm,
    // Arch) stay on the releases page, linked below the cards.
    file("linux", find(/-linux-x86_64\.AppImage$/i) || find(/^spin-[\d.]+-linux-x86_64\.tar\.gz$/i));
    file("windows", find(/setup-[\d.]+\.exe$/i));
    file("macos", find(/setup-[\d.]+-macos-aarch64\.dmg$/i));
    navigator.userAgentData?.getHighEntropyValues?.(["architecture"]).then((h) => {
      if (os === "windows" && h.architecture === "arm") file("windows", find(/setup-[\d.]+-arm64\.exe$/i));
      if (os === "macos" && h.architecture === "x86") file("macos", find(/setup-[\d.]+-macos-x86_64\.dmg$/i));
    }).catch(() => {});
  };
  // Kept for ten minutes so a reload doesn't spend the API's unauthenticated quota.
  const key = "spin-release";
  try {
    const hit = JSON.parse(sessionStorage.getItem(key) || "null");
    if (hit && Date.now() - hit.at < 600000) return show(hit.data);
  } catch {}
  fetch("https://api.github.com/repos/chanurholis/spin/releases/latest", { headers: { Accept: "application/vnd.github+json" } })
    .then((r) => (r.ok ? r.json() : r.status === 404 ? 404 : Promise.reject(r.status)))
    .then((data) => { try { sessionStorage.setItem(key, JSON.stringify({ at: Date.now(), data })); } catch {} show(data); })
    .catch(() => {});
})();
