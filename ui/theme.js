(function(){
  window.__toast=function(msg){
    var d=document.getElementById('__orbit_toast');
    if(!d){
      d=document.createElement('div');d.id='__orbit_toast';
      d.style.cssText='position:fixed;left:50%;bottom:28px;transform:translateX(-50%);z-index:2147483647;padding:10px 18px;border-radius:12px;background:#1c1c24;color:#e6e4f0;border:1px solid #2e2e3a;font:13.5px sans-serif;box-shadow:0 8px 24px rgba(0,0,0,.35);opacity:0;transition:opacity .2s;pointer-events:none';
      (document.body||document.documentElement).appendChild(d);
    }
    d.textContent=msg;d.style.opacity='1';
    clearTimeout(window.__tt);window.__tt=setTimeout(function(){d.style.opacity='0'},2200);
  };
  function boot(){
    if(!document.querySelector('meta[name=orbit]'))return;
    var h=document.documentElement;
    window.setTheme=function(t){h.setAttribute('data-theme',t);if(window.sky)window.sky();};
    window.setDev=function(on){h.setAttribute('data-dev',on?'1':'0');if(window.sky)window.sky();if(window.onDev)window.onDev(on);};
    setTheme(window.__orbit.theme);
    setDev(window.__orbit.dev);
  }
  if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',boot);else boot();
})();
