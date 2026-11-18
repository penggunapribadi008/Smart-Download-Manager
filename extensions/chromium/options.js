const $ = (id) => document.getElementById(id);
async function load() {
  let c = await chrome.storage.local.get({ port: 38597, token: '' });
  if (!c.token) {
    try {
      const j = await (await fetch(chrome.runtime.getURL('config.json'))).json();
      if (j && j.token) { c = { port: j.port || c.port, token: j.token }; await chrome.storage.local.set(c); }
    } catch (e) {}
  }
  $('port').value = c.port;
  $('token').value = c.token;
}
load();
$('save').onclick = async () => {
  await chrome.storage.local.set({
    port: parseInt($('port').value, 10) || 38597,
    token: $('token').value.trim()
  });
  $('msg').textContent = 'Tersimpan.';
  setTimeout(() => ($('msg').textContent = ''), 1500);
};
