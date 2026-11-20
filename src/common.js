const T = window.__TAURI__;
const invoke = (c, a) => T.core.invoke(c, a);
const listen = (e, f) => T.event.listen(e, f);
const $ = (s, r = document) => r.querySelector(s);

const ICONS = {
  plus: '<path d="M12 5v14M5 12h14"/>',
  pause: '<path d="M9 6v12M15 6v12"/>',
  play: '<path d="M8 5l11 7-11 7z"/>',
  trash: '<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 00.3 1.8l.1.1a2 2 0 11-2.8 2.8l-.1-.1a1.7 1.7 0 00-1.8-.3 1.7 1.7 0 00-1 1.5V21a2 2 0 11-4 0v-.1a1.7 1.7 0 00-1.1-1.5 1.7 1.7 0 00-1.8.3l-.1.1a2 2 0 11-2.8-2.8l.1-.1a1.7 1.7 0 00.3-1.8 1.7 1.7 0 00-1.5-1H3a2 2 0 110-4h.1a1.7 1.7 0 001.5-1.1 1.7 1.7 0 00-.3-1.8l-.1-.1a2 2 0 112.8-2.8l.1.1a1.7 1.7 0 001.8.3H9a1.7 1.7 0 001-1.5V3a2 2 0 114 0v.1a1.7 1.7 0 001 1.5 1.7 1.7 0 001.8-.3l.1-.1a2 2 0 112.8 2.8l-.1.1a1.7 1.7 0 00-.3 1.8V9a1.7 1.7 0 001.5 1H21a2 2 0 110 4h-.1a1.7 1.7 0 00-1.5 1z"/>',
  search: '<circle cx="11" cy="11" r="6"/><path d="M20 20l-4-4"/>',
  grid: '<rect x="4" y="4" width="6" height="6" rx="1"/><rect x="14" y="4" width="6" height="6" rx="1"/><rect x="4" y="14" width="6" height="6" rx="1"/><rect x="14" y="14" width="6" height="6" rx="1"/>',
  download: '<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>',
  check: '<path d="M5 12.5l4.5 4.5L19 7"/>',
  clock: '<circle cx="12" cy="12" r="8"/><path d="M12 8v4l3 2"/>',
  video: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M10 9.5v5l4.5-2.5z"/>',
  file: '<path d="M6 3h8l4 4v14H6z"/><path d="M9 13h6M9 17h6"/>',
  app: '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9h18M8 9v11"/>',
  archive: '<rect x="3" y="4" width="18" height="5" rx="1"/><path d="M5 9v11h14V9M10 13h4"/>',
  music: '<path d="M9 18V6l10-2v12"/><circle cx="6.5" cy="18" r="2.5"/><circle cx="16.5" cy="16" r="2.5"/>',
  folder: '<path d="M3 7a2 2 0 012-2h4l2 2h8a2 2 0 012 2v9a2 2 0 01-2 2H5a2 2 0 01-2-2z"/>',
  sun: '<circle cx="12" cy="12" r="4"/><path d="M12 3v2M12 19v2M3 12h2M19 12h2M5.6 5.6L7 7M17 17l1.4 1.4M18.4 5.6L17 7M7 17l-1.4 1.4"/>',
  moon: '<path d="M20 14.5A8 8 0 019.5 4 8 8 0 1020 14.5z"/>',
  min: '<path d="M5 12h14"/>',
  max: '<rect x="5" y="5" width="14" height="14" rx="1"/>',
  close: '<path d="M6 6l12 12M18 6L6 18"/>',
  tray: '<path d="M12 4v9M8.5 9.5L12 13l3.5-3.5M4 17v3h16v-3"/>',
  link: '<path d="M10 14a4 4 0 005.7 0l3-3a4 4 0 00-5.7-5.7l-1 1M14 10a4 4 0 00-5.7 0l-3 3a4 4 0 005.7 5.7l1-1"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 8h.01M11 12h1v5h1"/>',
  home: '<path d="M3 11l9-8 9 8"/><path d="M5 10v10h14V10"/>',
  db: '<ellipse cx="12" cy="5" rx="8" ry="3"/><path d="M4 5v6c0 1.7 3.6 3 8 3s8-1.3 8-3V5M4 11v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6"/>',
  kebab: '<circle cx="12" cy="5" r="1.7" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.7" fill="currentColor" stroke="none"/><circle cx="12" cy="19" r="1.7" fill="currentColor" stroke="none"/>',
  refresh: '<path d="M20 11a8 8 0 10-2.3 5.7"/><path d="M20 4v7h-7"/>',
  chev: '<path d="M6 9l6 6 6-6"/>',
  more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
  copy: '<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V6a2 2 0 00-2-2H6a2 2 0 00-2 2v8a2 2 0 002 2h2"/>'
};
const ic = (n) => `<svg viewBox="0 0 24 24">${ICONS[n] || ''}</svg>`;

// kategori ala IDM: [kunci, label, ikon]. Kategori buatan pengguna disimpan di localStorage (kunci "c:Nama").
const BASE_CATS = [
  ['compressed', 'Compressed', 'archive'],
  ['program', 'Program', 'app'],
  ['video', 'Video', 'video'],
  ['music', 'Music', 'music'],
  ['document', 'Document', 'file']
];
const customCats = () => {
  try {
    return JSON.parse(localStorage.getItem('sdm-cats') || '[]').map((x) => (typeof x === 'string' ? { n: x, d: '' } : x));
  } catch { return []; }
};
const getCats = () => BASE_CATS.concat(customCats().map((c) => ['c:' + c.n, c.n, 'folder']));
const catDir = (k) => { const c = customCats().find((x) => 'c:' + x.n === k); return c ? c.d || '' : ''; };
const normExts = (t) => [...new Set(String(t || '').toLowerCase().split(/[\s,;]+/).map((x) => x.replace(/^\.+/, '').replace(/[^a-z0-9]/g, '')).filter(Boolean))];
function addCustomCat(name, dir, exts) {
  name = name.trim().replace(/[\\/:*?"<>|]/g, '').slice(0, 24);
  if (!name) return null;
  if (getCats().some((c) => c[1].toLowerCase() === name.toLowerCase())) return null; // nama sudah dipakai
  localStorage.setItem('sdm-cats', JSON.stringify(customCats().concat({ n: name, d: dir || '', e: normExts(exts) })));
  return 'c:' + name;
}
function removeCustomCat(k) {
  localStorage.setItem('sdm-cats', JSON.stringify(customCats().filter((c) => 'c:' + c.n !== k)));
}
// kategori buatan pengguna yang cocok dengan jenis file (mis. mp4) — null jika tidak ada
const catByExt = (fn) => {
  const m = /\.([a-z0-9]+)$/i.exec(fn || '');
  if (!m) return null;
  const c = customCats().find((x) => (x.e || []).includes(m[1].toLowerCase()));
  return c ? 'c:' + c.n : null;
};
const findCat = (k) => getCats().find((c) => c[0] === k) || (k && k.startsWith('c:') ? [k, k.slice(2), 'folder'] : BASE_CATS[4]);
const catIcon = (k) => findCat(k)[2];

// ikon aplikasi: dikenali dari nama file / sumber unduhan (favicon situs resminya)
const APPS = {
  discord: 'discord.com', chrome: 'google.com/chrome', googlechrome: 'google.com/chrome', firefox: 'mozilla.org/firefox',
  vlc: 'videolan.org', steam: 'steampowered.com', spotify: 'spotify.com', telegram: 'telegram.org', whatsapp: 'whatsapp.com',
  zoom: 'zoom.us', obs: 'obsproject.com', '7z': '7-zip.org', winrar: 'rarlab.com', npp: 'notepad-plus-plus.org',
  notepad: 'notepad-plus-plus.org', vscode: 'code.visualstudio.com', git: 'git-scm.com', node: 'nodejs.org',
  python: 'python.org', epic: 'epicgames.com', riot: 'riotgames.com', nvidia: 'nvidia.com', qbittorrent: 'qbittorrent.org',
  utorrent: 'utorrent.com', anydesk: 'anydesk.com', teamviewer: 'teamviewer.com', figma: 'figma.com', slack: 'slack.com',
  skype: 'skype.com', brave: 'brave.com', opera: 'opera.com', edge: 'microsoft.com/edge', filezilla: 'filezilla-project.org',
  audacity: 'audacityteam.org', handbrake: 'handbrake.fr', blender: 'blender.org', gimp: 'gimp.org', krita: 'krita.org',
  inkscape: 'inkscape.org', postman: 'postman.com', docker: 'docker.com', capcut: 'capcut.com', wps: 'wps.com',
  idm: 'internetdownloadmanager.com', itunes: 'apple.com/itunes', line: 'line.me', tiktok: 'tiktok.com', cursor: 'cursor.com',
  claude: 'claude.ai', obsidian: 'obsidian.md', notion: 'notion.so', paint: 'getpaint.net', everything: 'voidtools.com'
};
const GENERIC_HOST = /(github|gitlab|sourceforge|mediafire|mega\.|google|dropbox|pixeldrain|1fichier|amazonaws|cloudfront|fastly|akamai|azureedge|onedrive|sharepoint|archive\.org|fosshub|softpedia|filehippo|cnet|gofile|wetransfer|transfer\.sh|cdn|download|files?\.|dl\.)/i;
function appIconUrl(d) {
  if (!d || !/\.(exe|msi|msix|apk|dmg|pkg|deb|rpm|appimage)$/i.test(d.filename || '')) return null;
  const tokens = d.filename.replace(/\.[^.]+$/, '').replace(/([a-z])([A-Z])/g, '$1 $2').toLowerCase().split(/[^a-z0-9+]+/).filter(Boolean);
  let dom = null;
  for (const k of Object.keys(APPS)) {
    if (tokens.some((t) => t === k || (k.length >= 4 && t.startsWith(k)))) { dom = APPS[k]; break; }
  }
  if (!dom) {
    const h = host(d.url).replace(/^www\./, '');
    if (h && !GENERIC_HOST.test(h) && h.includes('.')) dom = h;
  }
  return dom ? 'https://www.google.com/s2/favicons?sz=128&domain_url=' + encodeURIComponent('https://' + dom) : null;
}
// isi ikon: gambar ikon (jika ada) dengan cadangan ikon kategori bila gagal dimuat
function iconHtml(d, real) {
  const fb = ic(catIcon(d.category));
  const src = real || appIconUrl(d);
  if (!src) return fb;
  return `<span style="display:contents"><img src="${esc(src)}" alt="" draggable="false" data-fb="${esc(fb)}" onerror="this.parentNode.innerHTML=this.dataset.fb" onload="if(this.naturalWidth<=16&&this.src.indexOf('google.com/s2')>0)this.onerror()"></span>`;
}

const nf = (n, d = 1) => n.toLocaleString('id-ID', { minimumFractionDigits: d, maximumFractionDigits: d });
function fmtSize(b) {
  if (!b) return '—';
  if (b >= 1073741824) return nf(b / 1073741824, 2) + ' GB';
  if (b >= 1048576) return nf(b / 1048576, b >= 104857600 ? 0 : 1) + ' MB';
  if (b >= 1024) return nf(b / 1024, 0) + ' KB';
  return b + ' B';
}
const fmtSpeed = (b) => nf(b / 1048576, 1) + ' MB/s';
function fmtTime(s) {
  if (!isFinite(s) || s < 0) return '—';
  s = Math.round(s);
  const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), x = s % 60;
  const p = (n) => String(n).padStart(2, '0');
  return h > 0 ? `${h}:${p(m)}:${p(x)}` : `${p(m)}:${p(x)}`;
}
const esc = (s) => String(s ?? '').replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const host = (u) => { try { return new URL(u).host; } catch { return u; } };

// tema (dibagi antar jendela lewat localStorage)
const getTheme = () => localStorage.getItem('sdm-theme') || (matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
const applyTheme = () => { document.documentElement.dataset.theme = getTheme(); };
applyTheme();
addEventListener('storage', applyTheme);
function toggleTheme() {
  localStorage.setItem('sdm-theme', getTheme() === 'dark' ? 'light' : 'dark');
  applyTheme();
}


// ---- dialog bawaan aplikasi (pengganti confirm/alert bawaan browser) ----
function askBox({ title, text, ok = 'OK', cancel = 'Batal', danger = false, check = null, alertOnly = false }) {
  return new Promise((resolve) => {
    const ov = document.createElement('div');
    ov.className = 'ov';
    ov.innerHTML = `<div class="mcard sm" role="dialog">
      <div class="mt">${esc(title)}</div>
      <div class="mb">${esc(text).replace(/\n/g, '<br>')}</div>
      ${check ? `<label class="mck"><input type="checkbox" id="mck"><span>${esc(check)}</span></label>` : ''}
      <div class="mbtn">${alertOnly ? '' : `<button class="dbtn" data-r="0" type="button">${esc(cancel)}</button>`}<button class="dbtn ${danger ? 'danger' : 'pri'}" data-r="1" type="button">${esc(ok)}</button></div>
    </div>`;
    const finish = (r) => {
      removeEventListener('keydown', key, true);
      const checked = !!(ov.querySelector('#mck') && ov.querySelector('#mck').checked);
      ov.remove();
      resolve({ ok: r, checked });
    };
    function key(e) {
      if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); finish(false); }
      else if (e.key === 'Enter') { e.preventDefault(); e.stopPropagation(); finish(true); }
    }
    ov.addEventListener('click', (e) => {
      const b = e.target.closest('[data-r]');
      if (b) finish(b.dataset.r === '1');
      else if (e.target === ov && !alertOnly) finish(false);
    });
    addEventListener('keydown', key, true);
    document.body.appendChild(ov);
    const first = ov.querySelector('[data-r="1"]');
    if (first) first.focus();
  });
}
const alertBox = (title, text) => askBox({ title, text, alertOnly: true });

const copyText = (t) => { try { navigator.clipboard.writeText(t).catch(() => {}); } catch (e) {} };
