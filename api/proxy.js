const dns = require('dns').promises;
const net = require('net');

const UA = 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36';
const MAX = 6 * 1024 * 1024;

const INJECT = `<script>
(function(){
  function send(u){parent.postMessage({nav:u},'*')}
  document.addEventListener('click',function(e){
    var a=e.target.closest&&e.target.closest('a[href]'); if(!a)return;
    var h=a.getAttribute('href');
    if(!h||h.charAt(0)==='#'||/^(javascript|mailto|tel):/i.test(h))return;
    e.preventDefault(); send(a.href);
  },true);
  document.addEventListener('submit',function(e){
    var f=e.target; e.preventDefault();
    var u=new URL(f.getAttribute('action')||'',document.baseURI);
    new FormData(f).forEach(function(v,k){if(typeof v==='string')u.searchParams.set(k,v)});
    send(u.href);
  },true);
})();
</script>`;

function isPrivate(ip) {
  if (net.isIPv4(ip)) {
    const p = ip.split('.').map(Number);
    return p[0] === 10 || p[0] === 127 || p[0] === 0 ||
      (p[0] === 169 && p[1] === 254) ||
      (p[0] === 172 && p[1] >= 16 && p[1] <= 31) ||
      (p[0] === 192 && p[1] === 168) ||
      (p[0] === 100 && p[1] >= 64 && p[1] <= 127) ||
      p[0] >= 224;
  }
  const l = ip.toLowerCase();
  return l === '::1' || l === '::' || l.startsWith('fc') || l.startsWith('fd') ||
    l.startsWith('fe80') || l.startsWith('::ffff:');
}

async function safe(u) {
  if (u.protocol !== 'http:' && u.protocol !== 'https:') return false;
  if (u.port && u.port !== '80' && u.port !== '443') return false;
  const addrs = await dns.lookup(u.hostname, { all: true });
  return addrs.length > 0 && addrs.every(a => !isPrivate(a.address));
}

function page(res, code, msg) {
  res.status(code).setHeader('content-type', 'text/html; charset=utf-8');
  res.send('<body style="font:16px system-ui;background:#111;color:#ddd;padding:40px"><h3>Could not load this page</h3><p>' +
    String(msg).replace(/[<>&]/g, '') + '</p></body>');
}

module.exports = async (req, res) => {
  if (req.headers['sec-fetch-dest'] !== 'iframe') {
    return res.status(403).send('This proxy only works inside the Orbit demo.');
  }
  let url;
  try { url = new URL(req.query.url); } catch (e) { return page(res, 400, 'Invalid address'); }

  try {
    let r;
    for (let i = 0; i < 6; i++) {
      if (!(await safe(url))) return page(res, 403, 'This address is not allowed.');
      r = await fetch(url, {
        redirect: 'manual',
        signal: AbortSignal.timeout(8000),
        headers: { 'user-agent': UA, 'accept': 'text/html,application/xhtml+xml,*/*;q=0.8', 'accept-language': 'en-US,en;q=0.9' }
      });
      const loc = r.headers.get('location');
      if (r.status >= 300 && r.status < 400 && loc) { url = new URL(loc, url); continue; }
      break;
    }
    const type = r.headers.get('content-type') || 'application/octet-stream';
    const buf = Buffer.from(await r.arrayBuffer());
    if (buf.length > MAX) return page(res, 413, 'The page is too large.');

    res.setHeader('cache-control', 'no-store');
    if (/text\/html|application\/xhtml/i.test(type)) {
      let html = buf.toString('utf-8');
      html = html.replace(/<meta[^>]+http-equiv=["']?content-security-policy["']?[^>]*>/gi, '');
      const head = '<base href="' + url.href + '">' + INJECT;
      html = /<head[^>]*>/i.test(html) ? html.replace(/<head[^>]*>/i, m => m + head) : head + html;
      res.setHeader('content-type', 'text/html; charset=utf-8');
      return res.status(r.status).send(html);
    }
    res.setHeader('content-type', type);
    return res.status(r.status).send(buf);
  } catch (e) {
    return page(res, 502, 'The site did not respond (' + (e && e.name || 'error') + ').');
  }
};
