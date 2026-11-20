// Tombol "Unduh" yang muncul di atas video (seperti IDM): unduh sebagai MP4/MP3 lewat aplikasi.
(() => {
  if (window.__sdmVideoBtn) return;
  window.__sdmVideoBtn = true;

  let enabled = true;
  chrome.storage.local.get({ videoButton: true }).then((c) => { enabled = c.videoButton; });
  chrome.storage.onChanged.addListener((ch) => {
    if (ch.videoButton) { enabled = ch.videoButton.newValue; if (!enabled) hide(true); }
  });

  let host = null, root = null, pill = null, panel = null;
  let current = null, hideTimer = null, panelOpen = false;

  const CSS = `
    :host{all:initial}
    *{box-sizing:border-box;font-family:system-ui,'Segoe UI',sans-serif}
    .pill{position:fixed;display:none;align-items:center;gap:6px;height:30px;padding:0 12px 0 10px;border:0;border-radius:15px;
      background:#246bfd;color:#fff;font-size:12px;font-weight:600;cursor:pointer;box-shadow:0 2px 10px rgba(0,0,0,.45)}
    .pill:hover{background:#1f5fe0}
    .pill svg{width:15px;height:15px}
    .panel{position:fixed;display:none;width:250px;padding:6px;border-radius:10px;background:#141c2c;color:#e6ebf5;
      border:1px solid #2a3550;box-shadow:0 12px 32px rgba(0,0,0,.5);font-size:12px}
    .h{padding:6px 8px 8px;font-size:11px;color:#8a97b0}
    .it{display:flex;align-items:center;gap:10px;width:100%;padding:8px;border:0;border-radius:7px;background:none;color:inherit;text-align:left;cursor:pointer}
    .it:hover{background:#1f2a44}
    .it b{display:block;font-size:12.5px;font-weight:600}
    .it small{display:block;color:#8a97b0;font-size:10.5px;margin-top:1px;max-width:170px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
    .ic{width:28px;height:28px;border-radius:7px;background:#1b2740;display:grid;place-items:center;color:#6ea0ff;font-size:9.5px;font-weight:700;flex:none}
    .sep{height:1px;background:#2a3550;margin:5px 4px}
    .ft{padding:6px 8px 4px;font-size:10.5px;color:#8a97b0}
    .ft a{color:#6ea0ff;cursor:pointer;text-decoration:underline}
    .msg{padding:8px;font-size:11.5px}
    .msg.bad{color:#ff8a8a}
  `;
  const ICON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 11l5 5 5-5M5 20h14"/></svg>';

  function ensureUi() {
    if (host) return;
    host = document.createElement('div');
    host.style.cssText = 'all:initial;position:fixed;z-index:2147483647;top:0;left:0;width:0;height:0';
    root = host.attachShadow({ mode: 'closed' });
    root.innerHTML = `<style>${CSS}</style>
      <button class="pill" id="pill" type="button">${ICON}<span>Unduh</span></button>
      <div class="panel" id="panel"></div>`;
    pill = root.getElementById('pill');
    panel = root.getElementById('panel');
    pill.addEventListener('click', (e) => { e.stopPropagation(); panelOpen ? closePanel() : openPanel(); });
    panel.addEventListener('mouseenter', () => clearTimeout(hideTimer));
    pill.addEventListener('mouseenter', () => clearTimeout(hideTimer));
    document.documentElement.appendChild(host);
  }

  function bestVideo() {
    let best = null, area = 0;
    for (const v of document.querySelectorAll('video')) {
      const r = v.getBoundingClientRect();
      if (r.width < 240 || r.height < 135) continue;
      if (r.bottom < 0 || r.top > innerHeight || r.right < 0 || r.left > innerWidth) continue;
      if (isFinite(v.duration) && v.duration > 0 && v.duration < 5) continue; // GIF/loop pendek
      const a = r.width * r.height;
      if (a > area) { area = a; best = v; }
    }
    return best;
  }

  function place(v) {
    const r = v.getBoundingClientRect();
    const left = Math.max(8, Math.min(innerWidth - 100, r.right - 92));
    const top = Math.max(8, r.top + 12);
    pill.style.left = left + 'px';
    pill.style.top = top + 'px';
    panel.style.left = Math.max(8, Math.min(innerWidth - 258, left + 92 - 250)) + 'px';
    panel.style.top = top + 36 + 'px';
  }

  function show(v) {
    if (!enabled) return;
    ensureUi();
    current = v;
    place(v);
    pill.style.display = 'flex';
    clearTimeout(hideTimer);
    hideTimer = setTimeout(() => hide(false), 3500);
  }

  function hide(force) {
    if (!host) return;
    if (panelOpen && !force) return;
    pill.style.display = 'none';
    closePanel();
    current = null;
  }

  function closePanel() { panelOpen = false; if (panel) panel.style.display = 'none'; }

  const esc = (t) => String(t).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
  const short = (u) => { try { const x = new URL(u); return x.hostname + x.pathname.slice(0, 40); } catch (e) { return u.slice(0, 50); } };

  async function openPanel() {
    panelOpen = true;
    clearTimeout(hideTimer);
    panel.style.display = 'block';
    panel.innerHTML = `<div class="h">Smart Download Manager</div>
      <button class="it" data-k="mp4"><span class="ic">MP4</span><span><b>Unduh video</b><small>Pilih kualitas di aplikasi</small></span></button>
      <button class="it" data-k="mp3"><span class="ic">MP3</span><span><b>Unduh audio</b><small>Simpan sebagai MP3</small></span></button>
      <div id="det"></div>
      <div class="sep"></div>
      <div class="ft"><a id="off">Sembunyikan tombol ini</a></div>`;
    panel.querySelectorAll('[data-k]').forEach((b) => { b.onclick = () => send({ kind: b.dataset.k }); });
    panel.querySelector('#off').onclick = () => { chrome.storage.local.set({ videoButton: false }); hide(true); };
    try {
      const list = await chrome.runtime.sendMessage({ type: 'detected' });
      if (list && list.length) {
        const det = panel.querySelector('#det');
        det.innerHTML = '<div class="sep"></div><div class="h">Tautan media terdeteksi</div>' + list.slice(0, 4).map((d, i) =>
          `<button class="it" data-i="${i}"><span class="ic">${esc(d.type.toUpperCase().slice(0, 4))}</span><span><b>${esc(d.type.toUpperCase())}</b><small>${esc(short(d.url))}</small></span></button>`).join('');
        det.querySelectorAll('[data-i]').forEach((b) => {
          const d = list[+b.dataset.i];
          // berkas langsung diunduh biasa (multi-koneksi); m3u8/mpd lewat yt-dlp
          b.onclick = () => send({ url: d.url, direct: !/^(m3u8|mpd)$/.test(d.type), kind: 'mp4' });
        });
      }
    } catch (e) { /* abaikan */ }
  }

  async function send(opts) {
    panel.innerHTML = '<div class="msg">Mengirim ke aplikasi…</div>';
    let res = null;
    try { res = await chrome.runtime.sendMessage({ type: 'media', ...opts }); } catch (e) { res = { ok: false, error: 'Ekstensi tidak merespons.' }; }
    if (res && res.ok) {
      panel.innerHTML = '<div class="msg">Dikirim ke Smart Download Manager ✓</div>';
      setTimeout(() => hide(true), 1200);
    } else {
      panel.innerHTML = `<div class="msg bad">${esc((res && res.error) || 'Gagal mengirim.')}</div>`;
    }
  }

  // tombol muncul saat mouse berada di atas video atau saat video mulai diputar
  let raf = 0;
  document.addEventListener('mousemove', (e) => {
    if (raf || !enabled) return;
    raf = requestAnimationFrame(() => {
      raf = 0;
      const v = bestVideo();
      if (!v) return;
      const r = v.getBoundingClientRect();
      if (e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom) show(v);
    });
  }, { passive: true, capture: true });
  document.addEventListener('play', (e) => { if (enabled && e.target && e.target.tagName === 'VIDEO') { const v = bestVideo(); if (v) show(v); } }, true);
  addEventListener('scroll', () => { if (current && pill && pill.style.display === 'flex') place(current); }, { passive: true });
  addEventListener('resize', () => { if (current) place(current); });
  document.addEventListener('click', (e) => { if (panelOpen && e.target !== host) closePanel(); }, true);
})();
