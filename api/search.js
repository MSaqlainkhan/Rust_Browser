const esc = s => String(s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');
const clean = s => String(s||'').replace(/<[^>]+>/g,'').replace(/&quot;/g,'"').replace(/&amp;/g,'&').replace(/&#039;/g,"'");

module.exports = async (req, res) => {
  if (req.headers['sec-fetch-dest'] !== 'iframe') return res.status(403).send('Only works inside the Orbit demo.');
  const q = String(req.query.q || '').slice(0, 200).trim();

  const base = process.env.SEARCH_URL;
  if (base && q) {
    const target = base.indexOf('%s') > -1 ? base.replace('%s', encodeURIComponent(q)) : base + encodeURIComponent(q);
    res.statusCode = 302;
    res.setHeader('location', '/api/proxy?url=' + encodeURIComponent(target));
    return res.end();
  }

  let items = [];
  try {
    if (q) {
      const r = await fetch('https://en.wikipedia.org/w/api.php?action=query&list=search&format=json&srlimit=15&srsearch=' + encodeURIComponent(q), {
        headers: { 'user-agent': 'OrbitDemo/1.0 (https://github.com/MSaqlainkhan/Rust_Browser)' }, signal: AbortSignal.timeout(8000) });
      const j = await r.json();
      items = ((j.query && j.query.search) || []).map(x => ({
        title: x.title, url: 'https://en.wikipedia.org/wiki/' + encodeURIComponent(x.title.replace(/ /g, '_')), desc: clean(x.snippet) }));
    }
  } catch (e) {}

  const list = items.length ? items.map(x =>
    '<div class="r"><a href="' + esc(x.url) + '">' + esc(x.title) + '</a><cite>' + esc(x.url) + '</cite><p>' + esc(x.desc) + '</p></div>').join('')
    : '<p>No results found.</p>';
  const ext = '<div class="b">Search the whole web: ' + [['Google','https://www.google.com/search?q='],['DuckDuckGo','https://duckduckgo.com/?q='],['Bing','https://www.bing.com/search?q=']]
    .map(p => '<a data-ext target="_blank" rel="noopener" href="' + p[1] + encodeURIComponent(q) + '">' + p[0] + '</a>').join(' &middot; ') + ' (opens in a new tab)</div>';

  res.setHeader('content-type', 'text/html; charset=utf-8');
  res.setHeader('cache-control', 'no-store');
  res.send('<!doctype html><meta charset="utf-8"><body style="margin:0;background:#0e0e12;color:#e6e4f0;font:15px system-ui,sans-serif">' +
    '<style>.w{max-width:760px;margin:0 auto;padding:28px 20px}h3{font-weight:500;color:#8d8c99;margin:0 0 20px}' +
    '.b{margin:0 0 22px;color:#8d8c99;font-size:14px}.b a{font-size:14px}.r{margin:0 0 24px}' +
    'a{color:#c0c4ee;font-size:18px;text-decoration:none}a:hover{text-decoration:underline}' +
    'cite{display:block;color:#6f9a78;font-size:13px;margin:2px 0;font-style:normal;word-break:break-all}p{margin:4px 0;color:#b9b8c6;line-height:1.5}</style>' +
    '<div class="w"><h3>Results for "' + esc(q) + '" &middot; Wikipedia</h3>' + ext + list + '</div>' +
    '<script>document.addEventListener("click",function(e){var a=e.target.closest("a[href]");if(!a||a.hasAttribute("data-ext"))return;e.preventDefault();parent.postMessage({nav:a.href},"*")},true)</script></body>');
};
