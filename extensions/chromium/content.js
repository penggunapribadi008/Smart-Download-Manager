// Tombol (logo saja) di atas video, seperti IDM: unduh sebagai Video (MP4) atau Audio (MP3) lewat aplikasi.
(() => {
  if (window.__sdmVideoBtn) return;
  window.__sdmVideoBtn = true;

  let enabled = true;
  chrome.storage.local.get({ videoButton: true }).then((c) => { enabled = c.videoButton; });
  chrome.storage.onChanged.addListener((ch) => {
    if (ch.videoButton) { enabled = ch.videoButton.newValue; if (!enabled) hide(true); }
  });

  let host = null, root = null, pill = null, panel = null;
  let current = null, panelOpen = false;

  const CSS = `
    :host{all:initial}
    *{box-sizing:border-box;font-family:system-ui,'Segoe UI',sans-serif}
    .pill{position:fixed;display:none;align-items:center;justify-content:center;width:32px;height:32px;padding:0;border:0;border-radius:50%;
      background:#246bfd;color:#fff;cursor:pointer;box-shadow:0 2px 10px rgba(0,0,0,.45);opacity:.1;transition:opacity .18s ease,background .18s ease}
    .pill.near{opacity:.32}
    .pill:hover,.pill.on{opacity:1}
    .pill:hover{background:#1f5fe0}
    .pill svg{width:17px;height:17px}
    .panel{position:fixed;display:none;min-width:132px;padding:5px;border-radius:10px;background:#141c2c;color:#e6ebf5;
      border:1px solid #2a3550;box-shadow:0 12px 32px rgba(0,0,0,.5);font-size:13px}
    .it{display:flex;align-items:center;gap:10px;width:100%;padding:8px 10px;border:0;border-radius:7px;background:none;color:inherit;
      font-size:13px;font-weight:600;text-align:left;cursor:pointer}
    .it:hover{background:#1f2a44}
    .it svg{width:17px;height:17px;color:#6ea0ff;flex:none}
    .msg{padding:8px 10px;font-size:12px;white-space:nowrap}
    .msg.bad{color:#ff8a8a;white-space:normal;max-width:220px}
  `;
  const ICON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 11l5 5 5-5M5 20h14"/></svg>';
  const I_VIDEO = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M10 9.5v5l4.5-2.5z"/></svg>';
  const I_AUDIO = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/></svg>';

  function ensureUi() {
    if (host) return;
    host = document.createElement('div');
    host.style.cssText = 'all:initial;position:fixed;z-index:2147483647;top:0;left:0;width:0;height:0';
    root = host.attachShadow({ mode: 'closed' });
    root.innerHTML = `<style>${CSS}</style>
      <button class="pill" id="pill" type="button" aria-label="Smart Download Manager">${ICON}</button>
      <div class="panel" id="panel"></div>`;
    pill = root.getElementById('pill');
    panel = root.getElementById('panel');
    pill.addEventListener('click', (e) => { e.stopPropagation(); panelOpen ? closePanel() : openPanel(); });
    pill.addEventListener('mouseenter', warmUp);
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
    const left = Math.max(8, Math.min(innerWidth - 40, r.right - 44));
    const top = Math.max(8, r.top + 12);
    pill.style.left = left + 'px';
    pill.style.top = top + 'px';
    panel.style.left = Math.max(8, Math.min(innerWidth - 150, left + 32 - 140)) + 'px';
    panel.style.top = top + 38 + 'px';
  }

  // Tombol tetap ada selama video terlihat, tetapi redup (tidak mengganggu menonton).
  // Terang penuh hanya saat kursor di atas tombol; samar saat kursor di atas video; hampir hilang saat kursor di luar video.
  function show(v) {
    if (!enabled) return;
    ensureUi();
    current = v;
    place(v);
    pill.style.display = 'flex';
  }

  function hide(force) {
    if (!host) return;
    if (panelOpen && !force) return;
    pill.style.display = 'none';
    pill.classList.remove('near');
    closePanel();
    current = null;
  }

  function closePanel() {
    panelOpen = false;
    if (panel) panel.style.display = 'none';
    if (pill) pill.classList.remove('on');
  }

  // app mulai membaca info video begitu kursor menyentuh tombol, sehingga dialog langsung siap
  let warmed = '';
  function warmUp() {
    if (warmed === location.href) return;
    warmed = location.href;
    try { chrome.runtime.sendMessage({ type: 'prefetch' }); } catch (e) { /* abaikan */ }
  }

  const esc = (t) => String(t).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));

  function openPanel() {
    panelOpen = true;
    pill.classList.add('on');
    panel.style.display = 'block';
    panel.innerHTML = `<button class="it" data-k="mp4">${I_VIDEO}<span>Video</span></button>
      <button class="it" data-k="mp3">${I_AUDIO}<span>Audio</span></button>`;
    panel.querySelectorAll('[data-k]').forEach((b) => { b.onclick = () => send({ kind: b.dataset.k }); });
  }

  // alamat video langsung (bukan blob:) dari elemen <video> terbaik; cadangan untuk situs yang tidak dikenal yt-dlp
  function pageSrcs() {
    const out = [];
    const v = current || bestVideo();
    if (v) {
      const add = (u) => { if (u && /^https?:/i.test(u) && !out.includes(u)) out.push(u); };
      add(v.currentSrc); add(v.src);
      v.querySelectorAll('source').forEach((s) => add(s.src));
    }
    return out;
  }

  async function send(opts) {
    closePanel(); // tanpa pesan "Terkirim": dialog di aplikasi sudah jadi tandanya
    let res = null;
    try { res = await chrome.runtime.sendMessage({ type: 'media', title: document.title, srcs: pageSrcs(), ...opts }); } catch (e) { res = { ok: false, error: 'Ekstensi tidak merespons.' }; }
    if (!(res && res.ok)) {
      panelOpen = true;
      panel.style.display = 'block';
      panel.innerHTML = `<div class="msg bad">${esc((res && res.error) || 'Gagal mengirim.')}</div>`;
      setTimeout(() => closePanel(), 3500);
    }
  }

  // tombol muncul saat mouse berada di atas video atau saat video mulai diputar
  let raf = 0;
  document.addEventListener('mousemove', (e) => {
    if (raf || !enabled) return;
    raf = requestAnimationFrame(() => {
      raf = 0;
      const v = bestVideo();
      if (!v) { if (current) hide(false); return; }
      const r = v.getBoundingClientRect();
      const inside = e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
      if (inside) show(v); else if (current) place(current);
      if (pill) pill.classList.toggle('near', inside);
    });
  }, { passive: true, capture: true });
  document.addEventListener('play', (e) => { if (enabled && e.target && e.target.tagName === 'VIDEO') { const v = bestVideo(); if (v) show(v); } }, true);
  const refresh = () => {
    if (!current || !pill || pill.style.display !== 'flex') return;
    const v = bestVideo();
    if (v) { current = v; place(v); } else hide(false);
  };
  addEventListener('scroll', refresh, { passive: true });
  addEventListener('resize', refresh);
  document.addEventListener('click', (e) => { if (panelOpen && e.target !== host) closePanel(); }, true);
})();
