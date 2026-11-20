const on = document.getElementById('on');
const vb = document.getElementById('vb');
chrome.storage.local.get({ port: 38597, token: '', intercept: true, videoButton: true }).then(async (c) => {
  if (!c.token) {
    try { await chrome.runtime.sendMessage({ type: 'pair' }); c = await chrome.storage.local.get({ port: 38597, token: '', intercept: true }); } catch (e) {}
  }
  on.checked = c.intercept;
  vb.checked = c.videoButton;
  const st = document.getElementById('st');
  try {
    const r = await fetch(`http://127.0.0.1:${c.port}/ping`);
    st.textContent = r.ok ? (c.token ? 'Aplikasi terhubung.' : 'Aplikasi aktif, tapi belum terhubung. Buka ulang popup ini.') : 'Aplikasi tidak merespons.';
  } catch (e) {
    st.textContent = 'Aplikasi tidak berjalan.';
  }
});
on.onchange = () => chrome.storage.local.set({ intercept: on.checked });
vb.onchange = () => chrome.storage.local.set({ videoButton: vb.checked });
document.getElementById('opt').onclick = () => chrome.runtime.openOptionsPage();
