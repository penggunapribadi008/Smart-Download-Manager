// Tombol unduh untuk video, seperti IDM. Letaknya di bar kontrol pemutar (sebelah subtitle/pengaturan);
// bila pemutarnya tidak dikenal, jatuh ke tombol bulat hitam transparan di sudut video.
// Menu: unduh sebagai Video (MP4) atau Audio (MP3) lewat aplikasi.
(() => {
  if (window.__sdmVideoBtn) return;
  window.__sdmVideoBtn = true;

  // playlist video yang dikenali sniff.js (dunia halaman) diteruskan ke background untuk tab ini
  window.addEventListener('message', (e) => {
    const d = e.data;
    if (e.source !== window || !d || d.__sdm !== 1 || typeof d.url !== 'string') return;
    try { chrome.runtime.sendMessage({ type: 'found', url: d.url, kind: d.kind }); } catch (err) { /* abaikan */ }
  });

  let enabled = true;
  chrome.storage.local.get({ videoButton: true }).then((c) => { enabled = c.videoButton; scan(); });
  chrome.storage.onChanged.addListener((ch) => {
    if (ch.videoButton) { enabled = ch.videoButton.newValue; if (enabled) scan(); else hide(true); }
  });

  // lapisan mengambang: menu Video/Audio + tombol cadangan
  let host = null, root = null, pill = null, panel = null;
  // tombol di dalam bar kontrol pemutar
  let barHost = null, barBtn = null;
  let current = null, panelOpen = false, anchor = null, inBar = false;

  const CSS = `
    :host{all:initial}
    *{box-sizing:border-box;font-family:system-ui,'Segoe UI',sans-serif}
    .pill{position:fixed;display:none;align-items:center;justify-content:center;width:32px;height:32px;padding:0;
      border:1px solid rgba(255,255,255,.16);border-radius:50%;background:rgba(0,0,0,.6);color:#fff;cursor:pointer;
      opacity:.35;transition:opacity .18s ease,background .18s ease}
    .pill.near{opacity:.7}
    .pill:hover,.pill.on{opacity:1;background:rgba(0,0,0,.85)}
    .pill svg{width:17px;height:17px}
    .panel{position:fixed;display:none;min-width:132px;padding:5px;border-radius:10px;background:rgba(0,0,0,.82);color:#fff;
      border:1px solid rgba(255,255,255,.14);box-shadow:0 12px 32px rgba(0,0,0,.5);backdrop-filter:blur(6px);font-size:13px}
    .it{display:flex;align-items:center;gap:10px;width:100%;padding:8px 10px;border:0;border-radius:7px;background:none;color:inherit;
      font-size:13px;font-weight:600;text-align:left;cursor:pointer}
    .it:hover{background:rgba(255,255,255,.14)}
    .it svg{width:17px;height:17px;color:#fff;flex:none}
    .msg{padding:8px 10px;font-size:12px;white-space:nowrap}
    .msg.bad{color:#ff9a9a;white-space:normal;max-width:220px}
  `;
  const BAR_CSS = `
    :host{all:initial;display:inline-flex;align-items:center;justify-content:center;align-self:stretch;flex:none;vertical-align:top}
    button{all:unset;box-sizing:border-box;display:inline-flex;align-items:center;justify-content:center;width:100%;height:100%;
      cursor:pointer;color:#fff;opacity:.9;transition:opacity .15s ease}
    button:hover,button.on{opacity:1}
    svg{width:22px;height:22px;filter:drop-shadow(0 0 1px rgba(0,0,0,.45))}
  `;
  const ICON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11M7 11l5 5 5-5M5 20h14"/></svg>';
  const I_VIDEO = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M10 9.5v5l4.5-2.5z"/></svg>';
  const I_AUDIO = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/></svg>';

  // saat layar penuh, hanya isi elemen layar penuh yang terlihat, jadi lapisan ikut pindah ke sana
  function layerParent() {
    const fs = document.fullscreenElement;
    return fs && fs.tagName !== 'VIDEO' ? fs : document.documentElement;
  }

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
    pill.addEventListener('click', (e) => { e.stopPropagation(); panelOpen ? closePanel() : openPanel(pill); });
    pill.addEventListener('mouseenter', warmUp);
    layerParent().appendChild(host);
  }

  document.addEventListener('fullscreenchange', () => {
    if (host) layerParent().appendChild(host);
    closePanel();
    schedule();
  });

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

  // ---------- mencari bar kontrol pemutar ----------
  // hasil: { parent, before, w, h } = tempat menyisipkan tombol (sebelum elemen `before`) dan ukurannya
  function findBar(v) {
    // YouTube: tepat di sebelah tombol pengaturan (setelah subtitle)
    const yt = v.closest('.html5-video-player');
    if (yt) {
      const st = yt.querySelector('.ytp-settings-button');
      if (st && st.parentElement) return { parent: st.parentElement, before: st, w: '48px', h: '100%' };
    }
    // video.js
    const vjs = v.closest('.video-js');
    const vb = vjs && vjs.querySelector('.vjs-control-bar');
    if (vb) {
      const fs = vb.querySelector('.vjs-fullscreen-control');
      return { parent: vb, before: fs || null, w: '4em', h: '100%' };
    }
    // Plyr
    const pl = v.closest('.plyr');
    const pc = pl && pl.querySelector('.plyr__controls');
    if (pc) {
      const fs = pc.querySelector('[data-plyr="fullscreen"]');
      return { parent: fs ? fs.parentElement : pc, before: fs || null, w: '36px', h: '36px' };
    }
    // JW Player
    const jw = v.closest('.jwplayer');
    const jc = jw && jw.querySelector('.jw-button-container');
    if (jc) {
      const fs = jc.querySelector('.jw-icon-fullscreen');
      return { parent: jc, before: fs || null, w: '44px', h: '100%' };
    }
    return genericBar(v);
  }

  // pemutar lain: cari barisan tombol (>= 2) di 30% bawah video, sisipkan sebelum tombol paling kanan (biasanya layar penuh)
  function genericBar(v) {
    const vr = v.getBoundingClientRect();
    let a = v.parentElement;
    for (let i = 0; a && i < 6; i++, a = a.parentElement) {
      const groups = new Map();
      for (const b of a.querySelectorAll('button,[role="button"]')) {
        const r = b.getBoundingClientRect();
        if (r.width < 16 || r.width > 80 || r.height < 16 || r.height > 80) continue;
        if (r.top < vr.top + vr.height * 0.7 || r.bottom > vr.bottom + 4) continue;
        if (r.left < vr.left || r.right > vr.right + 4) continue;
        const p = b.parentElement;
        if (!p) continue;
        if (!groups.has(p)) groups.set(p, []);
        groups.get(p).push({ b, r });
      }
      let best = null;
      for (const [p, list] of groups) if (list.length >= 2 && (!best || list.length > best.list.length)) best = { p, list };
      if (best) {
        const last = best.list.reduce((m, x) => (x.r.right > m.r.right ? x : m));
        const avg = best.list.reduce((s, x) => s + x.r.height, 0) / best.list.length;
        const size = Math.max(24, Math.min(48, Math.round(avg))) + 'px';
        return { parent: best.p, before: last.b, w: size, h: size };
      }
    }
    return null;
  }

  function mountBar(t) {
    if (!barHost) {
      barHost = document.createElement('div');
      const r = barHost.attachShadow({ mode: 'closed' });
      r.innerHTML = `<style>${BAR_CSS}</style><button type="button" aria-label="Smart Download Manager" title="Smart Download Manager">${ICON}</button>`;
      barBtn = r.querySelector('button');
      barBtn.addEventListener('click', (e) => {
        e.stopPropagation();
        panelOpen ? closePanel() : openPanel(barBtn);
        barBtn.blur(); // supaya pintasan keyboard pemutar (spasi, k, dll.) tetap jalan
      });
      barBtn.addEventListener('mouseenter', warmUp);
      // jangan sampai pemutar menganggap ini klik pada video (jeda/putar, klik dua kali = layar penuh)
      for (const ev of ['mousedown', 'mouseup', 'pointerdown', 'pointerup', 'dblclick']) {
        barHost.addEventListener(ev, (e) => e.stopPropagation());
      }
    }
    barHost.style.width = t.w;
    barHost.style.height = t.h;
    if (barHost.parentNode !== t.parent || barHost.nextSibling !== (t.before || null)) {
      t.parent.insertBefore(barHost, t.before || null);
    }
  }

  function unmountBar() {
    if (barHost && barHost.parentNode) barHost.remove();
  }

  let scanTimer = 0;
  function schedule() {
    if (scanTimer) return;
    scanTimer = setTimeout(() => { scanTimer = 0; scan(); }, 350);
  }

  function scan() {
    if (!enabled) return;
    const v = bestVideo();
    if (!v) { if (!panelOpen) hide(false); return; }
    current = v;
    const t = findBar(v);
    if (t) {
      mountBar(t);
      inBar = true;
      if (pill) { pill.style.display = 'none'; pill.classList.remove('near', 'on'); }
      if (panelOpen && anchor === pill) closePanel();
    } else {
      unmountBar();
      inBar = false;
      if (panelOpen && anchor === barBtn) closePanel();
    }
  }

  // ---------- tombol cadangan (pemutar tidak dikenal) ----------
  function place(v) {
    const r = v.getBoundingClientRect();
    pill.style.left = Math.max(8, Math.min(innerWidth - 40, r.right - 44)) + 'px';
    pill.style.top = Math.max(8, r.top + 12) + 'px';
  }

  function show(v) {
    if (!enabled || inBar) return;
    ensureUi();
    current = v;
    place(v);
    pill.style.display = 'flex';
  }

  function hide(force) {
    if (panelOpen && !force) return;
    if (pill) { pill.style.display = 'none'; pill.classList.remove('near'); }
    unmountBar();
    inBar = false;
    closePanel();
    current = null;
  }

  // ---------- menu Video / Audio ----------
  function placePanel() {
    if (!panel || !anchor || !anchor.isConnected && anchor !== pill) return;
    const r = anchor.getBoundingClientRect();
    const w = panel.offsetWidth || 140;
    panel.style.left = Math.max(8, Math.min(innerWidth - w - 8, r.left + r.width / 2 - w / 2)) + 'px';
    if (anchor === pill) { // tombol di sudut atas video: menu turun ke bawah
      panel.style.top = r.bottom + 6 + 'px';
      panel.style.bottom = 'auto';
    } else { // tombol di bar bawah: menu naik ke atas
      panel.style.bottom = Math.max(8, innerHeight - r.top + 6) + 'px';
      panel.style.top = 'auto';
    }
  }

  function closePanel() {
    panelOpen = false;
    if (panel) panel.style.display = 'none';
    if (pill) pill.classList.remove('on');
    if (barBtn) barBtn.classList.remove('on');
  }

  // app mulai membaca info video begitu kursor menyentuh tombol, sehingga dialog langsung siap
  let warmed = '';
  function warmUp() {
    if (warmed === location.href) return;
    warmed = location.href;
    try { chrome.runtime.sendMessage({ type: 'prefetch' }); } catch (e) { /* abaikan */ }
  }

  const esc = (t) => String(t).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));

  function openPanel(a) {
    ensureUi();
    anchor = a;
    panelOpen = true;
    pill.classList.toggle('on', a === pill);
    if (barBtn) barBtn.classList.toggle('on', a === barBtn);
    panel.style.display = 'block';
    panel.innerHTML = `<button class="it" data-k="mp4">${I_VIDEO}<span>Video</span></button>
      <button class="it" data-k="mp3">${I_AUDIO}<span>Audio</span></button>`;
    panel.querySelectorAll('[data-k]').forEach((b) => { b.onclick = () => send({ kind: b.dataset.k }); });
    placePanel();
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
      placePanel();
      setTimeout(() => closePanel(), 3500);
    }
  }

  // ---------- pemicu ----------
  // tombol cadangan muncul saat mouse berada di atas video
  let raf = 0;
  document.addEventListener('mousemove', (e) => {
    if (raf || !enabled || inBar) return;
    raf = requestAnimationFrame(() => {
      raf = 0;
      if (inBar) return;
      const v = bestVideo();
      if (!v) { if (current) hide(false); return; }
      const r = v.getBoundingClientRect();
      const inside = e.clientX >= r.left && e.clientX <= r.right && e.clientY >= r.top && e.clientY <= r.bottom;
      if (inside) show(v); else if (current && pill) place(current);
      if (pill) pill.classList.toggle('near', inside);
    });
  }, { passive: true, capture: true });

  document.addEventListener('play', (e) => {
    if (!enabled || !e.target || e.target.tagName !== 'VIDEO') return;
    scan();
    if (!inBar) { const v = bestVideo(); if (v) show(v); }
  }, true);

  const refresh = () => {
    if (panelOpen) placePanel();
    schedule();
    if (!inBar && current && pill && pill.style.display === 'flex') {
      const v = bestVideo();
      if (v) { current = v; place(v); } else hide(false);
    }
  };
  addEventListener('scroll', refresh, { passive: true });
  addEventListener('resize', refresh);

  // pemutar dibuat/dirombak setelah halaman dimuat (YouTube berpindah halaman tanpa memuat ulang)
  document.addEventListener('yt-navigate-finish', schedule);
  new MutationObserver(schedule).observe(document.documentElement, { childList: true, subtree: true });
  schedule();

  document.addEventListener('click', (e) => {
    if (panelOpen && e.target !== host && e.target !== barHost) closePanel();
  }, true);
})();
