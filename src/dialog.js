// Satu halaman untuk semua dialog. Jenis dialog ditentukan dari label jendela:
//   new | settings | progress-<id> | done-<id>
const WIN = T.window.getCurrentWindow();
const parts = WIN.label.split('-');
const KIND = parts[0];
const ID = parts.slice(1).join('-');
const root = $('#win');
const closeWin = () => invoke('win_close');

const bar = (title, extra = '') =>
  `<div class="dbar" data-tauri-drag-region><span class="ttl">${title}</span><span class="sp"></span>${extra}<button class="x" id="cx" title="Tutup">${ic('close')}</button></div>`;

addEventListener('keydown', (e) => { if (e.key === 'Escape' && KIND !== 'progress') closeWin(); });

/* ================= Unduhan baru ================= */
async function initNew() {
  document.title = 'Unduhan baru';
  root.innerHTML = bar('Unduhan baru') + `
  <div class="dbody">
    <span class="lbl" style="top:23px">URL unduhan</span>
    <div class="field" style="top:17px;width:330px"><input id="u" placeholder="https://" spellcheck="false" autofocus></div>
    <span class="hint" id="hint" style="top:51px">Tempel tautan http atau https</span>
    <span class="lbl" style="top:84px">Nama file</span>
    <div class="field" style="top:77px;width:330px"><input id="fn" spellcheck="false"></div>
    <span class="lbl" style="top:122px">Simpan ke</span>
    <div class="field" style="top:115px;width:330px"><input id="dir" spellcheck="false"><span style="color:var(--dmute);display:grid">${ic('folder')}</span></div>
    <div class="pv"><div class="big" id="pvi"></div><b id="pve">—</b><span id="pvs">—</span></div>
    <span class="lbl" style="top:164px;color:var(--dmute);font-size:11px">Kategori</span>
    <div class="cats" id="cats" style="top:156px"></div>
    <span class="hint" id="meta" style="top:194px"></span>
    <div class="sep" style="top:229px"></div>
    <button class="dbtn" id="queue" style="left:14px;top:243px;width:168px" disabled>Tambahkan ke antrian</button>
    <button class="dbtn pri" id="go" style="left:346px;top:243px;width:120px" disabled>Mulai unduh</button>
    <button class="dbtn" id="cancel" style="left:470px;top:243px;width:76px">Batal</button>
  </div>`;
  $('#cx').onclick = closeWin;
  $('#cancel').onclick = closeWin;

  let settings = { connections: 8 };
  try { settings = await invoke('get_settings'); } catch {}
  let info = null, category = 'document', manualDir = false, manualName = false, extra = { referer: null, cookies: null }, timer = null;

  const hint = (t, bad) => { const h = $('#hint'); h.textContent = t; h.className = 'hint' + (bad ? ' bad' : ''); };
  $('#cats').innerHTML = CATS.map(([k, l]) => `<button class="cat" data-k="${k}">${l}</button>`).join('');

  function paintCat() {
    document.querySelectorAll('.cat').forEach((b) => b.classList.toggle('on', b.dataset.k === category));
    $('#pvi').innerHTML = ic(catIcon(category));
  }
  async function setCategory(k) {
    category = k;
    paintCat();
    if (!manualDir) $('#dir').value = await invoke('default_dir_for', { category: k });
  }
  function paintMeta() {
    const name = $('#fn').value;
    const dot = name.lastIndexOf('.');
    $('#pve').textContent = dot > 0 ? '.' + name.slice(dot + 1).toUpperCase() : '—';
    if (!info) { $('#pvs').textContent = '—'; $('#meta').textContent = ''; return; }
    $('#pvs').textContent = fmtSize(info.size);
    const conns = info.resumable ? Math.max(1, Math.min(settings.connections, Math.floor(info.size / 1048576))) : 1;
    $('#meta').textContent = (info.size ? fmtSize(info.size) : 'Ukuran tidak diketahui') + '  ·  ' +
      (info.resumable ? conns + ' koneksi paralel' : '1 koneksi (server tidak mendukung resume)');
  }
  const ready = () => { const ok = !!info && $('#fn').value.trim() && $('#dir').value.trim(); $('#go').disabled = !ok; $('#queue').disabled = !ok; };

  async function check() {
    const url = $('#u').value.trim();
    if (!/^https?:\/\//i.test(url)) { info = null; hint('Tempel tautan http atau https', url.length > 0); paintMeta(); ready(); return; }
    hint('Memeriksa tautan…');
    try {
      info = await invoke('probe_url', { url, referer: extra.referer, cookies: extra.cookies });
      if (!manualName) $('#fn').value = info.filename;
      await setCategory(info.category);
      hint('Tautan valid' + (info.https ? '  ·  Koneksi aman HTTPS' : ''));
    } catch (e) {
      info = null;
      hint(String(e), true);
    }
    paintMeta(); ready();
  }

  async function applyPending() {
    const p = await invoke('take_pending_new');
    if (!p) return;
    $('#u').value = p.url;
    extra = { referer: p.referer || null, cookies: p.cookies || null };
    manualName = !!p.filename;
    if (p.filename) $('#fn').value = p.filename;
    check();
  }

  $('#u').oninput = () => { clearTimeout(timer); timer = setTimeout(check, 500); };
  $('#u').onkeydown = (e) => { if (e.key === 'Enter') { clearTimeout(timer); check(); } };
  $('#fn').oninput = () => { manualName = true; category !== null && paintMeta(); ready(); };
  $('#dir').oninput = () => { manualDir = true; ready(); };
  $('#cats').onclick = (e) => { const b = e.target.closest('.cat'); if (b) setCategory(b.dataset.k); };

  async function submit(start) {
    $('#go').disabled = true; $('#queue').disabled = true;
    try {
      await invoke('add_download', {
        url: $('#u').value.trim(), filename: $('#fn').value.trim(), dir: $('#dir').value.trim(),
        category, start, referer: extra.referer, cookies: extra.cookies
      });
      closeWin();
    } catch (e) {
      hint(String(e), true); ready();
    }
  }
  $('#go').onclick = () => submit(true);
  $('#queue').onclick = () => submit(false);

  listen('new-request', applyPending);
  paintCat();
  await setCategory('document');
  await applyPending();
  $('#u').focus();
}

/* ================= Progres unduhan ================= */
async function initProgress() {
  document.title = 'Mengunduh file';
  root.innerHTML = bar('Mengunduh file',
    `<button id="bmin" title="Minimize">${ic('min')}</button><button id="btray" title="Minimize ke tray">${ic('tray')}</button>`) + `
  <div class="dbody">
    <div class="bigtile" style="left:14px;top:15px;width:40px;height:40px" id="ti"></div>
    <div class="nowrap" id="nm" style="position:absolute;left:64px;top:16px;right:110px;font-size:13px;font-weight:600"></div>
    <div class="nowrap" id="sub" style="position:absolute;left:64px;top:36px;right:110px;font-size:11px;color:var(--dmute)"></div>
    <div id="pct" style="position:absolute;right:14px;top:16px;font-size:20px;font-weight:600;color:var(--accT)">0%</div>
    <div class="pbar" style="top:70px"><i id="bar" style="width:0%"></i></div>
    <span id="of" style="position:absolute;left:14px;top:82px;font-size:11px;color:var(--dmute)"></span>
    <span id="cn" style="position:absolute;right:14px;top:82px;font-size:11px;color:var(--dmute)"></span>
    <div class="stat" style="position:absolute;left:14px;top:106px"><b id="s1">—</b><span>Kecepatan</span></div>
    <div class="stat" style="position:absolute;left:200px;top:106px"><b id="s2">—</b><span>Waktu tersisa</span></div>
    <div class="stat" style="position:absolute;left:386px;top:106px"><b id="s3">00:00</b><span>Waktu berjalan</span></div>
    <div class="segs" id="segs" style="top:148px"></div>
    <div class="sep" style="top:174px"></div>
    <label class="ck" style="top:192px"><input type="checkbox" id="auto"><span>Tutup jendela setelah selesai</span></label>
    <button class="dbtn pri" id="b1" style="left:376px;top:186px;width:88px">Jeda</button>
    <button class="dbtn" id="b2" style="left:470px;top:186px;width:76px">Batal</button>
  </div>`;
  $('#cx').onclick = closeWin;
  $('#bmin').onclick = () => invoke('win_minimize');
  $('#btray').onclick = () => invoke('win_hide');
  const auto = $('#auto');
  auto.checked = localStorage.getItem('sdm-autoclose') !== '0';
  auto.onchange = () => localStorage.setItem('sdm-autoclose', auto.checked ? '1' : '0');

  let d = null, elapsed = 0, lastTs = Date.now(), finished = false;

  function render() {
    if (!d) return;
    const pct = d.size > 0 ? Math.min(100, (d.downloaded / d.size) * 100) : d.status === 'done' ? 100 : 0;
    $('#ti').innerHTML = ic(catIcon(d.category));
    $('#nm').textContent = d.filename;
    $('#sub').textContent = d.error ? d.error : host(d.url);
    $('#sub').style.color = d.error ? 'var(--err)' : '';
    $('#pct').textContent = Math.round(pct) + '%';
    $('#bar').style.width = pct + '%';
    $('#of').textContent = d.size > 0 ? `${fmtSize(d.downloaded)} dari ${fmtSize(d.size)}` : fmtSize(d.downloaded);
    const live = d.segments.filter((s) => d.status === 'running').length;
    $('#cn').textContent = d.status === 'running' ? live + ' koneksi aktif' : ({ paused: 'Dijeda', queued: 'Antrian', error: 'Gagal', done: 'Selesai' }[d.status] || '');
    $('#s1').textContent = d.status === 'running' ? fmtSpeed(d.speed) : '—';
    $('#s2').textContent = d.status === 'running' && d.speed > 0 && d.size > 0 ? fmtTime((d.size - d.downloaded) / d.speed) : '—';
    const now = Date.now();
    if (d.status === 'running') elapsed += (now - lastTs) / 1000;
    lastTs = now;
    $('#s3').textContent = fmtTime(elapsed);
    $('#segs').innerHTML = d.segments.map((s) => {
      const len = s.end - s.start + 1;
      const r = d.resumable ? Math.min(1, s.done / len) : pct / 100;
      return `<div><i style="width:${(r * 100).toFixed(1)}%"></i></div>`;
    }).join('');
    const b1 = $('#b1'), b2 = $('#b2');
    if (d.status === 'done') {
      b1.textContent = 'Buka file'; b2.textContent = 'Tutup';
      b1.onclick = () => { invoke('open_file', { id: ID }); closeWin(); };
      b2.onclick = closeWin;
    } else {
      b1.textContent = d.status === 'running' ? 'Jeda' : 'Lanjutkan';
      b1.onclick = () => invoke(d.status === 'running' ? 'pause_download' : 'resume_download', { id: ID });
      b2.textContent = 'Batal';
      b2.onclick = async () => {
        if (!confirm('Batalkan unduhan ini dan hapus file sementaranya?')) return;
        await invoke('remove_download', { id: ID, deleteFile: true });
        closeWin();
      };
    }
    if (d.status === 'done' && !finished) {
      finished = true;
      if (auto.checked) { invoke('open_done', { id: ID }); setTimeout(closeWin, 150); }
    }
  }
  listen('downloads', (e) => {
    const f = e.payload.find((x) => x.id === ID);
    if (!f) { closeWin(); return; } // dihapus dari daftar
    d = f; render();
  });
  d = await invoke('get_download', { id: ID });
  if (!d) { closeWin(); return; }
  render();
}

/* ================= Unduhan selesai ================= */
async function initDone() {
  document.title = 'Unduhan selesai';
  const d = await invoke('get_download', { id: ID });
  if (!d) { closeWin(); return; }
  root.innerHTML = bar('Unduhan selesai') + `
  <div class="dbody">
    <div class="bigtile" style="left:20px;top:21px;width:48px;height:48px;border-radius:12px">${ic(catIcon(d.category)).replace('<svg', '<svg style="width:26px;height:26px"')}</div>
    <div class="nowrap" style="position:absolute;left:80px;right:20px;top:21px;font-size:14px;font-weight:600" id="nm"></div>
    <div style="position:absolute;left:80px;top:43px;font-size:12px;color:var(--dmute)">${fmtSize(d.size)}</div>
    <div class="nowrap" style="position:absolute;left:80px;right:20px;top:62px;font-size:12px;color:var(--dmute)" id="loc"></div>
    <div class="sep" style="top:104px"></div>
    <button class="dbtn" id="bf" style="left:282px;top:116px;width:112px">Buka folder</button>
    <button class="dbtn pri" id="bo" style="left:400px;top:116px;width:100px">Buka file</button>
  </div>`;
  $('#nm').textContent = d.filename;
  $('#loc').textContent = d.dir;
  $('#loc').title = d.dir;
  $('#cx').onclick = closeWin;
  $('#bf').onclick = () => invoke('open_folder', { id: ID });
  $('#bo').onclick = () => { invoke('open_file', { id: ID }); closeWin(); };
}

/* ================= Pengaturan ================= */
async function initSettings() {
  document.title = 'Pengaturan';
  const s = await invoke('get_settings');
  const token = await invoke('get_token');
  root.innerHTML = bar('Pengaturan') + `
  <div class="dbody">
    <div class="setrow" style="top:20px"><label>Jumlah koneksi per unduhan</label><div class="field"><input id="conn" type="number" min="1" max="32"></div></div>
    <div class="setrow" style="top:64px"><label>Tutup jendela utama ke tray</label><input type="checkbox" id="tray"></div>
    <div class="setrow" style="top:100px"><label>Tampilkan jendela Unduhan selesai</label><input type="checkbox" id="showdone"></div>
    <div class="sep" style="top:140px"></div>
    <div style="position:absolute;left:20px;top:152px;font-weight:600">Ekstensi browser</div>
    <div class="setrow" style="top:182px"><label>Port server lokal</label><div class="field"><input id="port" type="number" min="1024" max="65535"></div></div>
    <div class="setrow" style="top:226px"><label>Token pairing</label><div class="field"><input id="tok" readonly></div><button class="dbtn" id="cp" style="position:static;width:64px">Salin</button></div>
    <div style="position:absolute;left:20px;right:20px;top:268px;font-size:11px;color:var(--dmute);line-height:1.6">Tempel token ini di halaman Opsi ekstensi browser. Perubahan port berlaku setelah aplikasi dibuka ulang.</div>
    <div class="sep" style="top:330px"></div>
    <button class="dbtn" id="cancel" style="left:370px;top:344px;width:76px">Batal</button>
    <button class="dbtn pri" id="save" style="left:452px;top:344px;width:84px">Simpan</button>
  </div>`;
  $('#cx').onclick = closeWin;
  $('#cancel').onclick = closeWin;
  $('#conn').value = s.connections;
  $('#tray').checked = s.close_to_tray;
  $('#showdone').checked = s.show_done_window;
  $('#port').value = s.port;
  $('#tok').value = token;
  $('#cp').onclick = () => { navigator.clipboard && navigator.clipboard.writeText(token); $('#cp').textContent = 'Tersalin'; setTimeout(() => ($('#cp').textContent = 'Salin'), 1500); };
  $('#save').onclick = async () => {
    await invoke('save_settings', { settings: {
      connections: Math.max(1, Math.min(32, parseInt($('#conn').value, 10) || 8)),
      close_to_tray: $('#tray').checked,
      show_done_window: $('#showdone').checked,
      port: Math.max(1024, Math.min(65535, parseInt($('#port').value, 10) || 38597))
    } });
    closeWin();
  };
}

({ new: initNew, progress: initProgress, done: initDone, settings: initSettings }[KIND] || (() => closeWin()))();
