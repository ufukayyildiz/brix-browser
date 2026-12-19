import { createServer } from 'node:http';

// Real native-WebView regression fixture; no external ad network or user login.
createServer((request, response) => {
  response.setHeader('Content-Type', 'text/html; charset=utf-8');
  const path = new URL(request.url, 'http://127.0.0.1').pathname;
  if (path === '/ad') return response.end('<title>Reklam çerçevesi</title><p>Bu adres ana adres çubuğuna yazılmamalı.</p>');
  if (path === '/popup') return response.end('<title>İzin verilen pencere</title><h1>Elle açılan pencere</h1>');
  if (path === '/second') return response.end('<title>İkinci sayfa</title><h1>Gerçek sayfa gezintisi</h1><a href="/fixture">Geri dön</a>');
  response.end(`<!doctype html><meta charset="utf-8"><title>Adres regresyon denemesi</title>
    <style>body{font:18px system-ui;padding:35px}a,button,input{display:block;margin:20px 0;font:inherit}iframe{width:550px;height:80px}</style>
    <h1>Adres çubuğu denemesi</h1><p>Reklam çerçevesi 1 saniyede bir başka adrese gider.</p>
    <input aria-label="Sayfa içi alan" placeholder="Sayfa alanı">
    <iframe id="ad" src="/ad?initial=1"></iframe>
    <button onclick="window.open('/popup','_blank')">Açılır pencere isteği</button>
    <a href="/second">İkinci sayfaya git</a>
    <script>let n=0;const timer=setInterval(()=>{document.getElementById('ad').src='/ad?tracking='+ ++n;if(n>=20)clearInterval(timer)},1000)</script>`);
}).listen(1431, '127.0.0.1', () => console.log('Address fixture: http://127.0.0.1:1431/fixture'));
