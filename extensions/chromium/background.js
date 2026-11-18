// Mengalihkan unduhan browser ke Smart Download Manager lewat server lokal (127.0.0.1).
const DEFAULTS = { port: 38597, token: '', intercept: true };
// Jika token belum ada, baca config.json yang ditulis aplikasi ke folder ekstensi (pairing otomatis).
async function cfg() {
  let c = await chrome.storage.local.get(DEFAULTS);
  if (!c.token) {
    try {
      const j = await (await fetch(chrome.runtime.getURL('config.json'))).json();
      if (j && j.token) {
        c = { ...c, port: j.port || c.port, token: j.token };
        await chrome.storage.local.set({ port: c.port, token: c.token });
      }
    } catch (e) {
      // tidak ada config.json (ekstensi dipasang manual)
    }
  }
  return c;
}

async function cookieHeader(url) {
  try {
    const list = await chrome.cookies.getAll({ url });
    return list.map((c) => c.name + '=' + c.value).join('; ');
  } catch (e) {
    return '';
  }
}

async function send(payload) {
  const c = await cfg();
  const res = await fetch(`http://127.0.0.1:${c.port}/download`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', 'X-SDM-Token': c.token },
    body: JSON.stringify(payload)
  });
  return res.ok;
}

chrome.downloads.onCreated.addListener(async (item) => {
  const c = await cfg();
  if (!c.intercept || !c.token) return;
  const url = item.finalUrl || item.url;
  if (!/^https?:/i.test(url)) return;
  try {
    const ok = await send({
      url,
      referer: item.referrer || null,
      cookies: await cookieHeader(url)
    });
    if (ok) {
      chrome.downloads.cancel(item.id, () => chrome.downloads.erase({ id: item.id }));
    }
  } catch (e) {
    // Aplikasi tidak berjalan: biarkan browser mengunduh seperti biasa.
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
    console.warn('Smart Download Manager tidak berjalan atau token salah.', e);
  }
});
