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
    <div class="field" style="top:115px;width:330px"><input id="dir" spellcheck="false"><button id="pick" type="button" title="Pilih folder" style="border:0;background:none;color:var(--dmute);display:grid;padding:0;cursor:pointer">${ic('folder')}</button></div>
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
  let info = null, category = 'document', manualCat = false, manualDir = false, manualName = false, extra = { referer: null, cookies: null }, timer = null;

  const hint = (t, bad) => { const h = $('#hint'); h.textContent = t; h.className = 'hint' + (bad ? ' bad' : ''); };
  const catsBox = $('#cats');
  function drawCats() {
    const cur = findCat(category);
    catsBox.innerHTML = `<div class="dd" id="dd">
        <button class="selb" id="selb" type="button">${ic(cur[2])}<span>${esc(cur[1])}</span><span class="cv">${ic('chev')}</span></button>
        <div class="opts">${getCats().map(([k, l, i]) => `<div class="opt ${k === category ? 'on' : ''}" data-k="${esc(k)}">${ic(i)}<span>${esc(l)}</span>${k.startsWith('c:') ? '<span class="x" data-del="1" title="Hapus kategori">×</span>' : ''}</div>`).join('')}</div>
      </div>
      <button class="cadd" id="cadd" type="button" title="Tambah kategori">${ic('plus')}</button>`;
  }
  function paintCat() {
    drawCats();
    const d = { filename: $('#fn').value, url: $('#u').value, category };
    $('#pvi').innerHTML = iconHtml(d);
  }
  let curH = 320;
  function dropState(open) {
    const dd = $('#dd');
    if (dd) dd.classList.toggle('open', open);
    // HTML tidak bisa menggambar di luar jendela, jadi jendela diperbesar sementara agar daftar tidak terpotong
    const h = open ? Math.max(320, 34 + 187 + Math.min(getCats().length, 8) * 26 + 16) : 320;
    if (h !== curH) { curH = h; invoke('win_resize', { w: 560, h }); }
  }
  catsBox.onclick = async (e) => {
    e.stopPropagation();
    if (e.target.closest('#selb')) { dropState(!$('#dd').classList.contains('open')); return; }
    const del = e.target.closest('[data-del]');
    if (del) {
      const k = del.closest('.opt').dataset.k;
      const r = await askBox({ title: 'Hapus kategori "' + findCat(k)[1] + '"?', text: 'File yang sudah diunduh tidak ikut terhapus.', ok: 'Hapus', danger: true });
      if (r.ok) {
        removeCustomCat(k);
        dropState(false);
        if (category === k) { manualDir = false; setCategory('document'); } else paintCat();
      }
      return;
    }
    const o = e.target.closest('.opt');
    if (o) { dropState(false); setCategory(o.dataset.k); return; }
    if (e.target.closest('#cadd')) { dropState(false); openCatModal(); }
  };

  // dialog kategori baru: Nama, File Type, Folder
  function openCatModal() {
    const ov = document.createElement('div');
    ov.className = 'ov';
    ov.innerHTML = `<div class="mcard">
      <div class="mt">Kategori baru</div>
      <div class="mrow"><label>Nama</label><div class="field"><input id="cn" maxlength="24" placeholder="Contoh: Game Mod" spellcheck="false"></div></div>
      <div class="mrow"><label>File Type</label><div class="field"><input id="ce" placeholder="mp4, mkv, avi" spellcheck="false"></div></div>
      <div class="mrow"><label>Folder</label><div class="field"><input id="cd" placeholder="Otomatis (Downloads\\Nama)" spellcheck="false"><button id="cbr" type="button" title="Browse" style="border:0;background:none;color:var(--dmute);display:grid;padding:0;cursor:pointer">${ic('folder')}</button></div></div>
      <div class="mh" id="cmh">Pisahkan jenis file dengan koma, tanpa titik. File dengan jenis ini otomatis masuk ke kategori ini.</div>
      <div class="mbtn"><button class="dbtn" id="cc" type="button">Batal</button><button class="dbtn pri" id="cs" type="button" disabled>Simpan</button></div>
    </div>`;
    root.appendChild(ov);
    const mh = (t, bad) => { const h = ov.querySelector('#cmh'); h.textContent = t; h.className = 'mh' + (bad ? ' bad' : ''); };
    const close = () => ov.remove();
    ov.onclick = (e) => e.stopPropagation();
    ov.addEventListener('keydown', (e) => { if (e.key === 'Escape') { e.stopPropagation(); close(); } });
    ov.querySelector('#cn').focus();
    ov.querySelector('#cn').oninput = () => { ov.querySelector('#cs').disabled = !ov.querySelector('#cn').value.trim(); };
    ov.querySelector('#cbr').onclick = async () => {
      let p = '';
      try { p = await invoke('pick_folder', { title: 'Pilih folder untuk kategori ini', start: ov.querySelector('#cd').value || null }); } catch {}
      if (p) ov.querySelector('#cd').value = p;
    };
    ov.querySelector('#cc').onclick = close;
    ov.querySelector('#cs').onclick = () => {
      const k = addCustomCat(ov.querySelector('#cn').value, ov.querySelector('#cd').value.trim(), ov.querySelector('#ce').value);
      if (!k) { mh('Nama kategori sudah dipakai atau tidak valid.', true); return; }
      close();
      manualDir = false;
      setCategory(k);
    };
  }
  addEventListener('click', () => dropState(false));
  async function setCategory(k, auto) {
    category = k;
    if (!auto) manualCat = true;
    paintCat();
    if (!manualDir) $('#dir').value = catDir(k) || (await invoke('default_dir_for', { category: k }));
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
      if (!manualCat) await setCategory(catByExt(info.filename) || info.category, true); else paintCat();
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
  $('#fn').oninput = () => { manualName = true; paintMeta(); $('#pvi').innerHTML = iconHtml({ filename: $('#fn').value, url: $('#u').value, category }); ready(); };
  $('#dir').oninput = () => { manualDir = true; ready(); };
  $('#pick').onclick = async () => {
    let p = '';
    try { p = await invoke('pick_folder', { title: 'Pilih folder penyimpanan', start: $('#dir').value || null }); } catch {}
    if (p) { $('#dir').value = p; manualDir = true; ready(); }
  };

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
  await setCategory('document', true);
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
    <button class="dbtn pri" id="b1" style="left:376px;top:186px;width:88px">Jeda</button>
    <button class="dbtn" id="b2" style="left:470px;top:186px;width:76px">Batal</button>
  </div>`;
  $('#cx').onclick = closeWin;
  $('#bmin').onclick = () => invoke('win_minimize');
  $('#btray').onclick = () => invoke('win_hide');

  let d = null, elapsed = 0, lastTs = Date.now(), finished = false;

  function render() {
    if (!d || finished) return;
    const pct = d.size > 0 ? Math.min(100, (d.downloaded / d.size) * 100) : d.status === 'done' ? 100 : 0;
    $('#ti').innerHTML = iconHtml(d);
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
      b1.onclick = async () => { try { await invoke('open_file', { id: ID }); closeWin(); } catch (e) { await alertBox('Tidak bisa dibuka', String(e)); } };
      b2.onclick = closeWin;
    } else {
      b1.textContent = d.status === 'running' ? 'Jeda' : 'Lanjutkan';
      b1.onclick = () => invoke(d.status === 'running' ? 'pause_download' : 'resume_download', { id: ID });
      b2.textContent = 'Batal';
      b2.onclick = async () => {
        const r = await askBox({ title: 'Batalkan unduhan?', text: 'Unduhan dihentikan dan file sementaranya dihapus.', ok: 'Batalkan unduhan', cancel: 'Lanjutkan', danger: true });
        if (!r.ok) return;
        await invoke('remove_download', { id: ID, deleteFile: true });
        closeWin();
      };
    }
    if (d.status === 'done' && !finished) {
      finished = true;
      invoke('win_resize', { w: 520, h: 190 });
      buildDone(d);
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

function buildDone(d) {
  document.title = 'Unduhan selesai';
  root.innerHTML = bar('Unduhan selesai') + `
  <div class="dbody">
    <div class="bigtile" style="left:20px;top:21px;width:48px;height:48px;border-radius:12px"><span id="dic" style="display:contents">${iconHtml(d)}</span></div>
    <div class="nowrap" style="position:absolute;left:80px;right:20px;top:21px;font-size:14px;font-weight:600" id="nm"></div>
    <div style="position:absolute;left:80px;top:43px;font-size:12px;color:var(--dmute)">${fmtSize(d.size)}</div>
    <div class="nowrap" style="position:absolute;left:80px;right:20px;top:62px;font-size:12px;color:var(--dmute)" id="loc"></div>
    <div class="sep" style="top:104px"></div>
    <button class="dbtn" id="bf" style="left:282px;top:116px;width:112px">Buka folder</button>
    <button class="dbtn pri" id="bo" style="left:400px;top:116px;width:100px">Buka file</button>
  </div>`;
  $('#nm').textContent = d.filename;
  if (/\.(exe|msi)$/i.test(d.filename)) invoke('file_icon', { id: d.id }).then((r) => { if (r) $('#dic').innerHTML = iconHtml(d, r); }).catch(() => {});
  $('#loc').textContent = d.dir;
  $('#loc').title = d.dir;
  $('#cx').onclick = closeWin;
  const openIt = (cmd) => async () => {
    try { await invoke(cmd, { id: d.id }); closeWin(); } catch (e) { await alertBox('Tidak bisa dibuka', String(e)); }
  };
  $('#bf').onclick = openIt('open_folder');
  $('#bo').onclick = openIt('open_file');
}

/* ================= Unduhan selesai ================= */
async function initDone() {
  const d = await invoke('get_download', { id: ID });
  if (!d) { closeWin(); return; }
  buildDone(d);
}

/* ================= Pengaturan ================= */
async function initSettings() {
  document.title = 'Pengaturan';
  const s = await invoke('get_settings');
  const onoff = (id, on) => `<input type="checkbox" class="tg" id="${id}"${on ? ' checked' : ''}>`;
  const TABS = [['umum', 'Umum', 'settings'], ['unduhan', 'Unduhan', 'download'], ['folder', 'Folder', 'folder'], ['browser', 'Browser', 'link'], ['tentang', 'Tentang', 'info']];
  root.innerHTML = bar('Pengaturan') + `
  <div class="dbody"><div class="sx">
    <nav class="snav">${TABS.map(([k, l, i], n) => `<button data-t="${k}" class="${n ? '' : 'on'}">${ic(i)}<span>${l}</span></button>`).join('')}</nav>
    <div class="spane">
      <h2 id="sht">Umum</h2>
      <div class="pane on" data-p="umum">
        <div class="card">
          <div class="srow"><div class="sl"><b>Tutup jendela utama ke tray</b><small>Aplikasi tetap berjalan di latar belakang agar unduhan dari browser tetap tertangkap.</small></div>${onoff('tray', s.close_to_tray)}</div>
          <div class="srow"><div class="sl"><b>Tampilkan jendela Unduhan selesai</b></div>${onoff('showdone', s.show_done_window)}</div>
          <div class="srow"><div class="sl"><b>Mode gelap</b><small>Langsung diterapkan ke semua jendela.</small></div>${onoff('dark', getTheme() === 'dark')}</div>
        </div>
      </div>
      <div class="pane" data-p="unduhan">
        <div class="sh">KECEPATAN</div>
        <div class="card">
          <div class="srow"><div class="sl"><b>Batasi kecepatan unduh</b><small>Berlaku untuk semua unduhan sekaligus.</small></div>${onoff('lim', s.speed_limit)}</div>
          <div class="srow" id="limrow"><div class="sl"><b>Kecepatan maksimum</b></div>
            <div class="field"><input id="kbps" type="number" min="1" step="1"></div>
            <select id="unit"><option value="KB">KB/s</option><option value="MB">MB/s</option></select></div>
        </div>
        <div class="sh">KONEKSI</div>
        <div class="card">
          <div class="srow"><div class="sl"><b>Koneksi per unduhan</b><small>Lebih banyak bisa lebih cepat, tapi sebagian server menolaknya.</small></div><div class="field"><input id="conn" type="number" min="1" max="32"></div></div>
        </div>
      </div>
      <div class="pane" data-p="folder">
        <div class="sh">FOLDER SEMENTARA</div>
        <div class="card">
          <div class="srow"><div class="sl"><b>Simpan sementara di</b><small>File diunduh ke sini dulu, lalu dipindah ke folder tujuan saat selesai. Kosong = folder bawaan.</small></div></div>
          <div class="srow"><div class="field" style="flex:1;width:auto"><input id="tmp" spellcheck="false" placeholder="Folder bawaan"></div><button class="mini" id="tmppick" type="button">Browse…</button><button class="mini" id="tmpclr" type="button">Bawaan</button></div>
          <div class="pathbox" id="tmpdef"></div>
        </div>
        <div class="note">Folder tujuan tiap kategori diatur dari dialog Unduhan baru: pilih kategori, atau klik + untuk membuat kategori sendiri.</div>
      </div>
      <div class="pane" data-p="browser">
        <div class="card">
          <div class="srow"><div class="sl"><b>Pasang ekstensi browser</b><small>Unduhan di browser otomatis dialihkan ke aplikasi ini.</small></div>
            <div class="brs"><button class="mini" data-b="chrome" type="button">Chrome</button><button class="mini" data-b="edge" type="button">Edge</button><button class="mini" data-b="brave" type="button">Brave</button></div></div>
          <div class="srow"><div class="sl"><b>Folder ekstensi</b><small>Folder yang dipilih di Muat yang belum dikemas. Selalu berisi versi terbaru.</small></div><button class="mini" id="extdir" type="button">Buka folder ekstensi</button></div>
        </div>
        <div class="note box" id="extmsg">Klik salah satu browser. Aplikasi menyiapkan ekstensi dan langsung membuka halaman ekstensi browser tersebut. Pairing berjalan otomatis, tidak perlu token.</div>
      </div>
      <div class="pane" data-p="tentang">
        <div class="card"><div class="about"><img src="icon.png" alt=""><div><b>Smart Download Manager</b><div class="note" style="margin:2px 0 0" id="ver">Versi —</div></div></div></div>
        <div class="note">Download manager multi-koneksi dengan resume dan integrasi browser.<br>Data aplikasi disimpan di %LOCALAPPDATA%\Smart Download Manager.</div>
      </div>
    </div>
    <div class="sfoot">
      <button class="dbtn" id="cancel" style="right:104px;top:14px;width:80px">Batal</button>
      <button class="dbtn pri" id="save" style="right:16px;top:14px;width:84px">Simpan</button>
    </div>
  </div></div>`;
  $('#cx').onclick = closeWin;
  $('#cancel').onclick = closeWin;
  document.querySelectorAll('.snav button').forEach((b) => {
    b.onclick = () => {
      document.querySelectorAll('.snav button').forEach((x) => x.classList.toggle('on', x === b));
      document.querySelectorAll('.pane').forEach((p) => p.classList.toggle('on', p.dataset.p === b.dataset.t));
      $('#sht').textContent = TABS.find((t) => t[0] === b.dataset.t)[1];
    };
  });
  $('#conn').value = s.connections;
  $('#tmp').value = s.temp_dir || '';
  const k = s.speed_kbps || 1024;
  if (k >= 1024 && k % 1024 === 0) { $('#kbps').value = k / 1024; $('#unit').value = 'MB'; } else { $('#kbps').value = k; $('#unit').value = 'KB'; }
  const syncLim = () => $('#limrow').classList.toggle('off', !$('#lim').checked);
  $('#lim').onchange = syncLim; syncLim();
  try { const v = await T.app.getVersion(); $('#ver').textContent = 'Versi ' + v; } catch {}
  $('#tmppick').onclick = async () => {
    let p = '';
    try { p = await invoke('pick_folder', { title: 'Pilih folder sementara', start: $('#tmp').value || null }); } catch {}
    if (p) $('#tmp').value = p;
  };
  $('#tmpclr').onclick = () => { $('#tmp').value = ''; };
  invoke('default_temp_dir').then((p) => { $('#tmpdef').textContent = 'Folder bawaan: ' + p; }).catch(() => {});
  $('#dark').onchange = () => { localStorage.setItem('sdm-theme', $('#dark').checked ? 'dark' : 'light'); applyTheme(); };
  $('#extdir').onclick = async () => {
    const box = $('#extmsg');
    try {
      const dir = await invoke('open_extension_folder');
      copyText(dir);
      box.innerHTML = 'Folder ekstensi dibuka di Explorer (path juga sudah disalin): <br>' + esc(dir);
    } catch (e) { box.textContent = String(e); }
  };
  document.querySelectorAll('[data-b]').forEach((b) => {
    b.onclick = async () => {
      const box = $('#extmsg');
      try {
        const r = await invoke('install_extension', { browser: b.dataset.b });
        if (r === 'store') {
          box.textContent = 'Halaman ekstensi dibuka di browser. Klik Tambahkan, selesai.';
        } else {
          copyText(r);
          box.innerHTML = 'Halaman ekstensi browser dibuka. Di sana: <b>1)</b> nyalakan Mode pengembang, <b>2)</b> klik Muat yang belum dikemas, <b>3)</b> pilih folder ekstensi (tombol Buka folder ekstensi di atas, atau tempel dengan Ctrl+V): <br>' + esc(r);
        }
      } catch (e) { box.textContent = String(e); }
    };
  });
  $('#save').onclick = async () => {
    const v = Math.max(1, parseFloat($('#kbps').value) || 1024);
    await invoke('save_settings', { settings: {
      connections: Math.max(1, Math.min(32, parseInt($('#conn').value, 10) || 8)),
      close_to_tray: $('#tray').checked,
      show_done_window: $('#showdone').checked,
      port: s.port,
      speed_limit: $('#lim').checked,
      speed_kbps: Math.round(v * ($('#unit').value === 'MB' ? 1024 : 1)),
      temp_dir: $('#tmp').value.trim()
    } });
    closeWin();
  };
}

({ new: initNew, progress: initProgress, done: initDone, settings: initSettings }[KIND] || (() => closeWin()))();
