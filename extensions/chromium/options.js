const $ = (id) => document.getElementById(id);
async function load() {
  let c = await chrome.storage.local.get({ port: 38597, token: '' });
  if (!c.token) {
    try { await chrome.runtime.sendMessage({ type: 'pair' }); c = await chrome.storage.local.get({ port: 38597, token: '' }); } catch (e) {}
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
