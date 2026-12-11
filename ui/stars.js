(function(){
  var c=document.createElement('canvas');
  c.style.cssText='position:fixed;left:0;top:0;width:100%;height:100%;z-index:0;pointer-events:none';
  document.body.insertBefore(c,document.body.firstChild);
  var x=c.getContext('2d'),S=[],run=false,last=0;
  function size(){
    c.width=innerWidth;c.height=innerHeight;S=[];
    var n=Math.min(160,Math.floor(c.width*c.height/9000));
    for(var i=0;i<n;i++)S.push({x:Math.random()*c.width,y:Math.random()*c.height,
      r:Math.random()*1.3+.3,p:Math.random()*6.28,s:Math.random()*1.5+.5});
  }
  function draw(t){
    if(!run)return;
    requestAnimationFrame(draw);
    if(t-last<33)return;
    last=t;
    x.clearRect(0,0,c.width,c.height);
    for(var i=0;i<S.length;i++){
      var s=S[i],a=.3+.7*Math.abs(Math.sin(t/1000*s.s+s.p));
      x.globalAlpha=a;x.fillStyle=s.r>1.2?'#dfe3ff':'#ffffff';
      x.beginPath();x.arc(s.x,s.y,s.r,0,6.283);x.fill();
      if(s.r>1.3){x.globalAlpha=a*.25;x.beginPath();x.arc(s.x,s.y,s.r*3.2,0,6.283);x.fill();}
    }
  }
  window.sky=function(){
    var h=document.documentElement;
    var on=h.getAttribute('data-theme')!=='light'&&h.getAttribute('data-dev')!=='1';
    if(on&&!run){run=true;c.style.display='block';requestAnimationFrame(draw);}
    if(!on){run=false;c.style.display='none';}
  };
  addEventListener('resize',size);
  size();sky();
})();
