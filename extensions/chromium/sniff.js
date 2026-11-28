// Berjalan di dunia JavaScript halaman (MAIN world), di semua frame/iframe.
// Tugasnya: mengenali playlist video (HLS/DASH) yang diambil pemutar lewat fetch/XHR, walau alamatnya
// tidak berakhiran .m3u8 (isi berawalan #EXTM3U). Hasilnya dikirim ke content.js lewat postMessage.
(() => {
  if (window.__sdmSniff) return;
  window.__sdmSniff = true;
  const seen = new Set();
  const URL_RE = /\.(m3u8|mpd)(\?|#|$)|\.(mp4|webm|mkv|flv|mp3|m4a)(\?|#|$)/i;
  const TEXTY = /mpegurl|dash\+xml|octet-stream|text\/plain|binary|^$/i;

  function report(url, kind) {
    try {
      const abs = new URL(url, location.href).href;
      if (!/^https?:/i.test(abs) || seen.has(abs)) return;
      seen.add(abs);
      window.postMessage({ __sdm: 1, url: abs, kind }, '*');
    } catch (e) { /* abaikan */ }
  }

  function headIsPlaylist(bytes) {
    try {
      const t = new TextDecoder().decode(bytes.subarray(0, 16)).replace(/^\uFEFF/, '').trimStart();
      return t.startsWith('#EXTM3U');
    } catch (e) { return false; }
  }

  // ---- fetch ----
  const of = window.fetch;
  if (typeof of === 'function') {
    window.fetch = function (...a) {
      const p = of.apply(this, a);
      try {
        const reqUrl = typeof a[0] === 'string' ? a[0] : a[0] && a[0].url;
        p.then(async (res) => {
          try {
            const u = res.url || reqUrl;
            if (!u) return;
            if (URL_RE.test(u)) { report(u, 'url'); return; }
            const ct = res.headers.get('content-type') || '';
            const len = parseInt(res.headers.get('content-length') || '0', 10);
            if (!TEXTY.test(ct) || len > 2000000 || !res.body) return;
            const rd = res.clone().body.getReader();
            const { value } = await rd.read();
            rd.cancel();
            if (value && headIsPlaylist(value)) report(u, 'playlist');
          } catch (e) { /* abaikan */ }
        }, () => {});
      } catch (e) { /* abaikan */ }
      return p;
    };
  }

  // ---- XMLHttpRequest ----
  const oo = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function (m, u, ...rest) {
    try {
      this.__sdmUrl = u;
      this.addEventListener('load', () => {
        try {
          const url = this.responseURL || this.__sdmUrl;
          if (!url) return;
          if (URL_RE.test(url)) { report(url, 'url'); return; }
          const ct = this.getResponseHeader('content-type') || '';
          if (!TEXTY.test(ct)) return;
          if (this.responseType === '' || this.responseType === 'text') {
            const t = (this.responseText || '').slice(0, 16).replace(/^\uFEFF/, '').trimStart();
            if (t.startsWith('#EXTM3U')) report(url, 'playlist');
          } else if (this.responseType === 'arraybuffer' && this.response && this.response.byteLength < 2000000) {
            if (headIsPlaylist(new Uint8Array(this.response))) report(url, 'playlist');
          }
        } catch (e) { /* abaikan */ }
      });
    } catch (e) { /* abaikan */ }
    return oo.call(this, m, u, ...rest);
  };
})();
