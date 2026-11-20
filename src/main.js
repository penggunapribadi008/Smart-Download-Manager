let items = [];
let sel = new Set();
let lib = 'all';
let kind = 'all';
let q = '';
let settings = { port: 38597 };
let lastKey = '';
let anchor = null; // baris acuan untuk Shift+klik

const STATUS = {
  running: ['Berjalan', 'run'],
  paused: ['Dijeda', 'warn'],
  queued: ['Antrian', ''],
  done: ['Selesai', 'ok'],
  error: ['Gagal', 'bad']
};
const TITLES = { all: 'Semua Unduhan', running: 'Sedang Berjalan', done: 'Unduhan Selesai', queued: 'Antrian' };

document.querySelectorAll('[data-i]').forEach((e) => (e.innerHTML = ic(e.dataset.i)));
$('#wmin').innerHTML = ic('min');
$('#wmax').innerHTML = ic('max');
$('#wx').innerHTML = ic('close');
$('#wmin').onclick = () => invoke('win_minimize');
$('#wmax').onclick = () => invoke('win_toggle_max');
$('#wx').onclick = () => invoke('win_close');

const targets = () => items.filter((i) => sel.has(i.id));
// tanpa pilihan, tombol jeda/lanjut berlaku untuk semua unduhan
const scope = () => (sel.size ? targets() : items);
const view = () =>
  items.filter(
    (i) =>
      (lib === 'all' || i.status === lib) &&
      (kind === 'all' || i.category === kind) &&
      (i.filename.toLowerCase().includes(q) || i.url.toLowerCase().includes(q))
  );

function drawSide() {
  const c = (f) => items.filter(f).length;
  const nav = (k, v, label, icon, count, on) =>
    `<button class="nav ${on ? 'on' : ''}" data-k="${k}" data-v="${esc(v)}">${ic(icon)}<span>${esc(label)}</span><span class="n">${count}</span></button>`;
  const total = items.filter((i) => i.status === 'done').reduce((a, i) => a + i.size, 0);
  $('#side').innerHTML =
    '<div class="sec">PUSAT</div>' +
    nav('lib', 'all', 'Semua', 'home', items.length, lib === 'all' && kind === 'all') +
    nav('lib', 'running', 'Berjalan', 'play', c((i) => i.status === 'running'), lib === 'running') +
    nav('lib', 'done', 'Selesai', 'check', c((i) => i.status === 'done'), lib === 'done') +
    nav('lib', 'queued', 'Antrian', 'clock', c((i) => i.status === 'queued'), lib === 'queued') +
    '<div class="sec gap">KATEGORI</div>' +
    getCats().map(([k, l, icon]) => nav('kind', k, l, icon, c((i) => i.category === k), kind === k)).join('') +
    `<div class="store">${ic('db')}<div><small>Total Unduhan</small><b>${fmtSize(total)}</b></div></div>`;
}

// ikon asli file (untuk .exe/.msi yang sudah selesai) diambil dari Windows, disimpan sementara
const iconCache = new Map();
function realIcon(i) {
  if (i.status !== 'done' || !/\.(exe|msi)$/i.test(i.filename)) return null;
  if (!iconCache.has(i.id)) {
    iconCache.set(i.id, null);
    invoke('file_icon', { id: i.id }).then((r) => { if (r) { iconCache.set(i.id, r); draw(true); } }).catch(() => {});
  }
  return iconCache.get(i.id);
}

const QUICK = {
  running: ['pause', 'pause', 'Jeda'],
  paused: ['resume', 'play', 'Lanjutkan'],
  queued: ['resume', 'play', 'Mulai'],
  error: ['resume', 'play', 'Coba lagi'],
  done: ['folder', 'folder', 'Buka folder']
};

function row(i) {
  const [label, cls] = STATUS[i.status] || ['—', ''];
  const pct = i.size > 0 ? Math.min(100, (i.downloaded / i.size) * 100) : i.status === 'done' ? 100 : 0;
  const run = i.status === 'running';
  const eta = run && i.speed > 0 && i.size > 0 ? fmtTime((i.size - i.downloaded) / i.speed) : '—';
  const pcls = i.status === 'paused' ? 'paused' : i.status === 'error' ? 'err' : '';
  const tip = i.error ? ` title="${esc(i.error)}"` : '';
  const q = QUICK[i.status];
  const on = sel.has(i.id);
  const pill = i.status === 'done' ? `<span class="st ok ic">${ic('check')}${label}</span>` : `<span class="st ${cls}"${tip}>${label}</span>`;
  return `<div class="row ${on ? 'sel' : ''}" data-id="${i.id}">
    <span class="nm"><span class="tile">${iconHtml(i, realIcon(i))}</span><span class="t"><b title="${esc(i.filename)}">${esc(i.filename)}</b><small>${esc(host(i.url) || '—')} · ${esc(findCat(i.category)[1])}</small></span></span>
    <span class="mu2">${fmtSize(i.size)}</span>
    <span class="pg ${pcls}"><span class="track"><i style="width:${pct}%"></i></span><em>${Math.round(pct)}%</em></span>
    <span class="${run ? '' : 'dim'}">${run ? fmtSpeed(i.speed) : '—'}</span>
    <span class="${run ? '' : 'dim'}">${eta}</span>
    <span>${pill}</span>
    <span class="ra">${on ? `<button class="ib del" data-bulkdel="1" title="Hapus yang dipilih (${sel.size})">${ic('trash')}</button>` : q ? `<button class="ib qa" data-q="${q[0]}" data-id="${i.id}" title="${q[2]}">${ic(q[1])}</button>` : ''}<button class="ib more" data-more="${i.id}" title="Lainnya">${ic('kebab')}</button></span>
  </div>`;
}

function drawRows() {
  const v = view();
  $('#cnt').textContent = v.length + ' file' + (sel.size ? ' · ' + sel.size + ' dipilih' : '');
  $('#tbl').innerHTML =
    `<div class="row h"><span>Nama File</span><span>Ukuran</span><span>Progress</span><span>Kecepatan</span><span>ETA</span><span>Status</span><span></span></div>` +
    (v.length
      ? v.map(row).join('')
      : `<div class="empty"><div class="eic">${ic('download')}</div><b>Belum ada unduhan di sini</b><span>Klik tombol <b style="display:inline;font-size:inherit">+</b> di kanan atas, tempel tautan,<br>atau unduh langsung lewat ekstensi browser.</span></div>`);
}

function drawFoot() {
  const run = items.filter((i) => i.status === 'running');
  $('#sp').textContent = fmtSpeed(run.reduce((a, i) => a + i.speed, 0));
  $('#act').textContent = run.length ? run.length + ' unduhan aktif' : 'Tidak ada unduhan aktif';
  $('#lim').textContent = settings.speed_limit
    ? 'Batas kecepatan: ' + (settings.speed_kbps >= 1024 ? nf(settings.speed_kbps / 1024, settings.speed_kbps % 1024 ? 1 : 0) + ' MB/s' : settings.speed_kbps + ' KB/s')
    : '';
}

function drawBar() {
  const t = targets();
  const sc = scope();
  $('#pa').disabled = !sc.some((i) => i.status === 'running');
  $('#re').disabled = !sc.some((i) => ['paused', 'queued', 'error'].includes(i.status));
  $('#de').disabled = t.length === 0;
  $('#pa').title = t.length ? 'Jeda yang dipilih' : 'Jeda semua';
  $('#re').title = t.length ? 'Lanjutkan yang dipilih' : 'Lanjutkan semua';
  $('#de').title = t.length ? `Hapus ${t.length} yang dipilih (Del)` : 'Pilih unduhan dengan Ctrl+klik';
}

function draw(force) {
  const key = JSON.stringify([items, [...sel], lib, kind, q, getCats(), settings.speed_limit, settings.speed_kbps]);
  if (!force && key === lastKey) return;
  lastKey = key;
  const scroll = $('#tbl').scrollTop;
  drawSide();
  drawRows();
  drawFoot();
  drawBar();
  $('#ttl').textContent = kind !== 'all' ? findCat(kind)[1] || 'Unduhan' : TITLES[lib];
  $('#tbl').scrollTop = scroll;
}

// ---- interaksi (delegasi event, tahan re-render) ----
$('#side').onclick = (e) => {
  const b = e.target.closest('.nav');
  if (!b) return;
  if (b.dataset.k === 'lib') { lib = b.dataset.v; kind = 'all'; } else { kind = b.dataset.v; lib = 'all'; }
  draw();
};
// Pembuka file/folder: tampilkan peringatan jika file atau foldernya sudah dipindahkan/dihapus
async function act(cmd, id) {
  try { await invoke(cmd, { id }); } catch (e) { await alertBox('Tidak bisa dibuka', String(e)); }
}

$('#tbl').onclick = (e) => {
  const qa = e.target.closest('[data-q]');
  if (qa) {
    const id = qa.dataset.id;
    const c = qa.dataset.q;
    if (c === 'folder') act('open_folder', id);
    else invoke(c === 'pause' ? 'pause_download' : 'resume_download', { id });
    return;
  }
  if (e.target.closest('[data-bulkdel]')) { removeMany(targets().map((i) => i.id)); return; }
  const more = e.target.closest('.more');
  if (more) { showMenu(more.dataset.more, e.clientX, e.clientY); e.stopPropagation(); return; }
  const r = e.target.closest('.row[data-id]');
  if (!r) { if (sel.size) { sel.clear(); anchor = null; draw(); } return; }
  const id = r.dataset.id;
  if (e.ctrlKey || e.metaKey) {
    sel.has(id) ? sel.delete(id) : sel.add(id);
    anchor = id;
  } else if (e.shiftKey && anchor) {
    const ids = view().map((i) => i.id);
    const a = ids.indexOf(anchor);
    const b = ids.indexOf(id);
    if (a >= 0 && b >= 0) { sel.clear(); ids.slice(Math.min(a, b), Math.max(a, b) + 1).forEach((x) => sel.add(x)); }
  } else {
    // klik biasa: pilih satu baris saja (Ctrl+klik untuk memilih lebih dari satu)
    if (sel.size === 1 && sel.has(id)) return;
    sel.clear();
    sel.add(id);
    anchor = id;
  }
  draw();
};
$('#tbl').ondblclick = (e) => {
  if (e.target.closest('.ra')) return;
  const r = e.target.closest('.row[data-id]');
  if (!r) return;
  const d = items.find((i) => i.id === r.dataset.id);
  if (!d) return;
  if (d.status === 'done') act('open_file', d.id);
  else invoke('open_progress', { id: d.id });
};
$('#tbl').oncontextmenu = (e) => {
  const r = e.target.closest('.row[data-id]');
  if (!r) return;
  e.preventDefault();
  showMenu(r.dataset.id, e.clientX, e.clientY);
};
$('#q').oninput = () => { q = $('#q').value.toLowerCase(); draw(); };

$('#add').onclick = () => invoke('open_new_dialog', { url: null });
$('#set').onclick = () => invoke('open_settings');
$('#pa').onclick = () => scope().filter((i) => i.status === 'running').forEach((i) => invoke('pause_download', { id: i.id }));
$('#re').onclick = () => scope().filter((i) => ['paused', 'queued', 'error'].includes(i.status)).forEach((i) => invoke('resume_download', { id: i.id }));
$('#de').onclick = () => removeMany(targets().map((i) => i.id));

async function redo(id) {
  const d = items.find((i) => i.id === id);
  if (!d) return;
  const r = await askBox({
    title: 'Unduh ulang?',
    text: d.status === 'done' ? `"${d.filename}" akan diunduh lagi dari awal dan file lama akan ditimpa.` : `"${d.filename}" akan diunduh lagi dari awal.`,
    ok: 'Unduh ulang'
  });
  if (!r.ok) return;
  try { await invoke('redownload', { id }); } catch (e) { await alertBox('Tidak bisa mengunduh ulang', String(e)); }
}

async function removeMany(ids) {
  if (!ids.length) return;
  const many = ids.length > 1;
  const r = await askBox({
    title: many ? `Hapus ${ids.length} unduhan?` : 'Hapus unduhan?',
    text: many ? 'Unduhan yang dipilih akan dihapus dari daftar.' : 'Unduhan ini akan dihapus dari daftar.',
    check: 'Hapus juga file dari disk',
    ok: 'Hapus',
    danger: true
  });
  if (!r.ok) return;
  for (const id of ids) await invoke('remove_download', { id, deleteFile: r.checked });
  ids.forEach((id) => sel.delete(id));
  items = await invoke('list_downloads');
  draw(true);
}

// menu konteks
let menuEl = null;
function closeMenu() { if (menuEl) { menuEl.remove(); menuEl = null; } }
function showMenu(id, x, y) {
  closeMenu();
  const d = items.find((i) => i.id === id);
  if (!d) return;
  const list = [];
  if (d.status === 'done') list.push(['Buka file', 'file', () => act('open_file', id)]);
  list.push(['Buka folder', 'folder', () => act('open_folder', id)]);
  if (d.status === 'running') list.push(['Jeda', 'pause', () => invoke('pause_download', { id })]);
  if (['paused', 'queued', 'error'].includes(d.status)) list.push(['Lanjutkan', 'play', () => invoke('resume_download', { id })]);
  if (d.status !== 'done') list.push(['Lihat progres', 'download', () => invoke('open_progress', { id })]);
  if (d.status !== 'running') list.push(['Unduh ulang', 'refresh', () => redo(id)]);
  list.push(['Salin tautan', 'link', () => copyText(d.url)]);
  list.push(['Hapus', 'trash', () => removeMany([id]), 'del']);
  menuEl = document.createElement('div');
  menuEl.className = 'menu';
  list.forEach(([label, icon, fn, cls]) => {
    const b = document.createElement('button');
    if (cls) b.className = cls;
    b.innerHTML = ic(icon) + '<span></span>';
    b.querySelector('span').textContent = label;
    b.onclick = () => { closeMenu(); fn(); };
    menuEl.appendChild(b);
  });
  document.body.appendChild(menuEl);
  const r = menuEl.getBoundingClientRect();
  menuEl.style.left = Math.min(x, innerWidth - r.width - 8) + 'px';
  menuEl.style.top = Math.min(y, innerHeight - r.height - 8) + 'px';
}
addEventListener('click', closeMenu);
addEventListener('blur', closeMenu);

addEventListener('keydown', (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); $('#q').focus(); }
  const typing = document.activeElement && document.activeElement.tagName === 'INPUT';
  if (e.key === 'Delete' && !typing) removeMany(targets().map((i) => i.id));
  if (e.key === 'Escape' && !typing && sel.size) { sel.clear(); draw(); }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a' && !typing) { e.preventDefault(); view().forEach((i) => sel.add(i.id)); draw(); }
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'n') { e.preventDefault(); $('#add').click(); }
});

addEventListener('storage', () => draw());
listen('settings-changed', async () => { try { settings = await invoke('get_settings'); } catch {} draw(true); });

// ---- data dari backend ----
listen('downloads', (e) => {
  items = e.payload;
  const ids = new Set(items.map((i) => i.id));
  sel.forEach((id) => { if (!ids.has(id)) sel.delete(id); });
  draw();
});

async function refresh() {
  try { items = await invoke('list_downloads'); draw(); } catch {}
}
addEventListener('focus', refresh);
document.addEventListener('visibilitychange', () => { if (!document.hidden) refresh(); });

(async () => {
  try { settings = await invoke('get_settings'); } catch {}
  items = await invoke('list_downloads');
  draw(true);
})();
