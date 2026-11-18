const on = document.getElementById('on');
chrome.storage.local.get({ port: 38597, token: '', intercept: true }).then(async (c) => {
  if (!c.token) {
    try {
      const j = await (await fetch(chrome.runtime.getURL('config.json'))).json();
      if (j && j.token) { c.port = j.port || c.port; c.token = j.token; await chrome.storage.local.set({ port: c.port, token: c.token }); }
    } catch (e) {}
  }
  on.checked = c.intercept;
  const st = document.getElementById('st');
  try {
    const r = await fetch(`http://127.0.0.1:${c.port}/ping`);
    st.textContent = r.ok ? (c.token ? 'Aplikasi terhubung.' : 'Aplikasi aktif, tapi token belum diisi.') : 'Aplikasi tidak merespons.';
  } catch (e) {
    st.textContent = 'Aplikasi tidak berjalan.';
  }
});
on.onchange = () => chrome.storage.local.set({ intercept: on.checked });
document.getElementById('opt').onclick = () => chrome.runtime.openOptionsPage();
