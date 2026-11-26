// Mengalihkan unduhan browser ke Smart Download Manager lewat server lokal (127.0.0.1).
const DEFAULTS = { port: 38597, token: '', intercept: true };
const bypass = new Map(); // url -> waktu: unduhan yang sengaja dikembalikan ke browser
const handled = new Map(); // url -> waktu: sudah diserahkan ke aplikasi, jangan diproses/diunduh lagi oleh browser
const HANDLED_MS = 15000;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const markHandled = (...urls) => urls.forEach((u) => u && handled.set(u, Date.now()));
const unmarkHandled = (...urls) => urls.forEach((u) => u && handled.delete(u));
const isHandled = (...urls) => urls.some((u) => u && handled.has(u) && Date.now() - handled.get(u) < HANDLED_MS);

// Pairing otomatis: token diminta dari aplikasi yang sedang berjalan, tidak perlu disalin manual.
async function cfg() {
  let c = await chrome.storage.local.get(DEFAULTS);
  if (!c.token) {
    try {
      const r = await fetch(`http://127.0.0.1:${c.port}/pair`, { signal: AbortSignal.timeout(2000) });
      const j = await r.json();
      if (j && j.token) {
        c = { ...c, token: j.token };
        await chrome.storage.local.set({ token: j.token });
      }
    } catch (e) {
      // aplikasi belum berjalan
    }
  }
  return c;
}

async function appAlive(c) {
  try {
    const r = await fetch(`http://127.0.0.1:${c.port}/ping`, { signal: AbortSignal.timeout(1000) });
    return r.ok;
  } catch (e) {
    return false;
  }
}

async function cookieHeader(url) {
  try {
    const list = await chrome.cookies.getAll({ url });
    return list.map((c) => c.name + '=' + c.value).join('; ');
  } catch (e) {
    return '';
  }
}

async function send(payload, path = '/download') {
  let c = await cfg();
  let res = await postDownload(c, payload, path);
  if (res.status === 401) {
    // token berubah (aplikasi diinstal ulang): pairing ulang sekali
    await chrome.storage.local.set({ token: '' });
    c = await cfg();
    res = await postDownload(c, payload, path);
  }
  return res.ok;
}

// Pemanasan: app membaca info video di latar belakang saat kursor menyentuh tombol video,
// jadi dialog Unduh video langsung siap begitu dibuka.
async function prefetchMedia(sender) {
  const tabUrl = sender.tab && sender.tab.url;
  if (!/^https?:/i.test(tabUrl || '')) return;
  const c = await cfg();
  if (!c.token) return;
  try {
    await postDownload(c, { url: tabUrl, referer: tabUrl, cookies: await cookieHeader(tabUrl) }, '/prefetch');
  } catch (e) { /* app belum berjalan: abaikan */ }
}

// ---- deteksi media di halaman (untuk tombol video) ----
const detected = new Map(); // tabId -> Map(url -> {url, type})
chrome.webRequest.onBeforeRequest.addListener((d) => {
  if (d.tabId < 0) return;
  const u = d.url;
  let type = null;
  if (/\.m3u8(\?|#|$)/i.test(u)) type = 'm3u8';
  else if (/\.mpd(\?|#|$)/i.test(u)) type = 'mpd';
  else { const m = /\.(mp4|webm|mkv|flv|mp3|m4a|ogg|wav)(\?|#|$)/i.exec(u); if (m) type = m[1].toLowerCase(); }
  if (!type) return;
  if (/(\/|=|_|-)(seg|segment|chunk|frag|init)[-_]?\d*\.(mp4|m4a|webm)/i.test(u)) return; // potongan kecil
  if (!detected.has(d.tabId)) detected.set(d.tabId, new Map());
  const m = detected.get(d.tabId);
  m.set(u, { url: u, type });
  if (m.size > 12) m.delete(m.keys().next().value);
}, { urls: ['<all_urls>'], types: ['media', 'xmlhttprequest', 'other'] });
chrome.tabs.onUpdated.addListener((id, info) => { if (info.status === 'loading' && info.url) detected.delete(id); });
chrome.tabs.onRemoved.addListener((id) => detected.delete(id));

async function sendMedia(m, sender) {
  const tabUrl = sender.tab && sender.tab.url;
  const url = m.url || tabUrl;
  if (!/^https?:/i.test(url || '')) return { ok: false, error: 'Tautan halaman tidak valid.' };
  const c = await chrome.storage.local.get(DEFAULTS);
  if (!(await appAlive(c))) return { ok: false, error: 'Aplikasi Smart Download Manager belum berjalan.' };
  const payload = { url, referer: tabUrl || null, cookies: await cookieHeader(url), title: (m.title || (sender.tab && sender.tab.title) || '').slice(0, 200) };
  if (!m.direct) payload.media = m.kind === 'mp3' ? 'mp3' : 'mp4';
  // tautan video langsung (dari elemen <video> dan permintaan jaringan halaman) sebagai cadangan
  const cand = [];
  const addCand = (u) => { if (u && /^https?:/i.test(u) && u !== url && !cand.includes(u)) cand.push(u); };
  (m.srcs || []).forEach(addCand);
  const seen = sender.tab && detected.get(sender.tab.id);
  if (seen) {
    const rank = { m3u8: 0, mpd: 1, mp4: 2, webm: 3, mkv: 4, flv: 5 };
    [...seen.values()].reverse()
      .sort((a, b) => (rank[a.type] ?? 9) - (rank[b.type] ?? 9))
      .forEach((d) => addCand(d.url));
  }
  if (cand.length) payload.candidates = cand.slice(0, 8);
  if (sender.url && sender.url !== tabUrl) payload.referer = sender.url; // video di dalam iframe: referer = alamat iframe
  try {
    return { ok: await send(payload, m.direct ? '/download' : '/media') };
  } catch (e) {
    return { ok: false, error: 'Tidak bisa menghubungi aplikasi.' };
  }
}

function postDownload(c, payload, path = '/download') {
  return fetch(`http://127.0.0.1:${c.port}${path}`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'X-SDM-Token': c.token },
    body: JSON.stringify(payload)
  });
}

// Hentikan unduhan browser sampai benar-benar berhenti, lalu hapus dari daftar unduhan browser.
async function stopBrowserDownload(id) {
  for (let i = 0; i < 4; i++) {
    await new Promise((res) => chrome.downloads.cancel(id, () => { void chrome.runtime.lastError; res(); }));
    const [it] = await chrome.downloads.search({ id });
    if (!it || it.state !== 'in_progress') break;
    await sleep(150);
  }
  await new Promise((res) => chrome.downloads.erase({ id }, () => { void chrome.runtime.lastError; res(); }));
}

// Kembalikan true jika unduhan sudah diserahkan ke aplikasi (dan dibatalkan di browser).
async function handleDownload(item) {
  const c = await chrome.storage.local.get(DEFAULTS);
  if (!c.intercept) return false;
  if (item.byExtensionId === chrome.runtime.id) return false; // unduhan balik buatan ekstensi ini
  const url = item.finalUrl || item.url;
  if (!/^https?:/i.test(url)) return false; // blob:, data:, file: tetap dikerjakan browser
  // Unduhan lama yang dipulihkan/dilanjutkan browser saat dinyalakan (bukan klik pengguna): biarkan browser
  // mengurusnya sendiri, jangan memunculkan dialog Unduhan baru tiba-tiba.
  const started = Date.parse(item.startTime || '');
  if (started && Date.now() - started > 30000) return false;
  if (item.state && item.state !== 'in_progress') return false;
  if (bypass.has(url) || bypass.has(item.url)) return false;
  // URL yang sama baru saja diserahkan ke aplikasi: hentikan salinan dari browser tanpa dialog baru
  if (isHandled(url, item.url)) { await stopBrowserDownload(item.id); return true; }
  if (!(await appAlive(c))) return false; // aplikasi mati: biarkan browser mengunduh
  markHandled(url, item.url);

  // 1) hentikan unduhan browser SEKARANG, sebelum bicara dengan aplikasi (mencegah unduhan ganda)
  await stopBrowserDownload(item.id);

  // 2) serahkan ke aplikasi
  let ok = false;
  try {
    ok = await send({ url, referer: item.referrer || null, cookies: await cookieHeader(url) });
  } catch (e) {
    ok = false;
  }

  // 3) gagal? kembalikan ke browser supaya unduhan tidak hilang
  if (!ok) {
    unmarkHandled(url, item.url);
    bypass.set(url, Date.now());
    bypass.set(item.url, Date.now());
    setTimeout(() => { bypass.delete(url); bypass.delete(item.url); }, 30000);
    chrome.downloads.download({ url: item.url });
  }
  return true;
}

// Keputusan diambil saat onCreated; onDeterminingFilename menahan browser (dan jendela "Save As")
// sampai keputusan selesai. Jika dialihkan ke aplikasi, tidak ada jendela Save As yang muncul.
const deciding = new Map();
chrome.downloads.onCreated.addListener((item) => {
  deciding.set(item.id, handleDownload(item).catch(() => false));
});
chrome.downloads.onDeterminingFilename.addListener((item, suggest) => {
  const p = deciding.get(item.id);
  if (!p) { suggest(); return false; }
  p.then((intercepted) => {
    deciding.delete(item.id);
    if (!intercepted) suggest();
  }).catch(() => suggest());
  return true; // saran nama diberikan secara asinkron
});

// Jaring pengaman: unduhan browser yang URL-nya sudah ada di aplikasi dihentikan lagi bila masih berjalan
chrome.downloads.onChanged.addListener(async (delta) => {
  if (!delta.state && !delta.filename && !delta.url) return;
  const [it] = await chrome.downloads.search({ id: delta.id });
  if (it && it.state === 'in_progress' && !bypass.has(it.url) && isHandled(it.finalUrl, it.url)) stopBrowserDownload(it.id);
});

chrome.runtime.onMessage.addListener((m, sender, reply) => {
  if (!m) return;
  if (m.type === 'pair') {
    cfg().then((c) => reply({ ok: !!c.token }));
    return true;
  }
  if (m.type === 'detected') {
    const t = sender.tab && detected.get(sender.tab.id);
    reply(t ? [...t.values()].reverse() : []);
    return false;
  }
  if (m.type === 'media') {
    sendMedia(m, sender).then(reply);
    return true;
  }
  if (m.type === 'prefetch') {
    prefetchMedia(sender);
    return false;
  }
});

chrome.runtime.onStartup.addListener(() => cfg());
chrome.runtime.onInstalled.addListener(() => {
  cfg();
  chrome.contextMenus.create({
    id: 'sdm-link',
    title: 'Unduh dengan Smart Download Manager',
    contexts: ['link', 'video', 'audio']
  });
});

chrome.contextMenus.onClicked.addListener(async (info, tab) => {
  const url = info.linkUrl || info.srcUrl;
  if (!url) return;
  try {
    await send({ url, referer: tab && tab.url ? tab.url : null, cookies: await cookieHeader(url) });
  } catch (e) {
    console.warn('Smart Download Manager tidak berjalan.', e);
  }
});
