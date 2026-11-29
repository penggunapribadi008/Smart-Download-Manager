const on = document.getElementById('on');
const vb = document.getElementById('vb');
chrome.storage.local.get({ port: 38597, token: '', intercept: true, videoButton: true }).then(async (c) => {
  if (!c.token) {
    try { await chrome.runtime.sendMessage({ type: 'pair' }); c = await chrome.storage.local.get({ port: 38597, token: '', intercept: true }); } catch (e) {}
  }
  on.checked = c.intercept;
  vb.checked = c.videoButton;
  const st = document.getElementById('stt'), dot = document.getElementById('dot');
  const show = (t, k) => { st.textContent = t; dot.className = k; };
  try {
    const r = await fetch(`http://127.0.0.1:${c.port}/ping`);
    if (r.ok) { c.token ? show('Aplikasi terhubung', 'ok') : show('Aplikasi aktif, belum terhubung. Buka ulang popup ini.', 'warn'); } else { show('Aplikasi tidak merespons', 'bad'); }
  } catch (e) {
    show('Aplikasi tidak berjalan', 'bad');
  }
});
on.onchange = () => chrome.storage.local.set({ intercept: on.checked });
vb.onchange = () => chrome.storage.local.set({ videoButton: vb.checked });
