const $ = (id) => document.getElementById(id);
chrome.storage.local.get({ port: 38597, token: '' }).then((c) => {
  $('port').value = c.port;
  $('token').value = c.token;
});
$('save').onclick = async () => {
  await chrome.storage.local.set({
    port: parseInt($('port').value, 10) || 38597,
    token: $('token').value.trim()
  });
  $('msg').textContent = 'Tersimpan.';
  setTimeout(() => ($('msg').textContent = ''), 1500);
};
