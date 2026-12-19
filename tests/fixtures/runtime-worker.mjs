// Benign manual HTTPS fixture. Deploy to a disposable workers.dev Worker;
// no bindings, credentials, third-party requests or automatic downloads.
export default {
  async fetch(request) {
    const url = new URL(request.url);
    if (request.method !== 'GET') return new Response('GET only', { status: 405 });
    if (url.pathname === '/no-content') return new Response(null, { status: 204 });
    if (url.pathname === '/blocked-redirect') return Response.redirect('http://fixture.invalid/', 302);
    if (url.pathname === '/tiny.txt') return new Response('Brix Browser functional download check.\n', {
      headers: { 'Content-Type': 'text/plain', 'Content-Disposition': 'attachment; filename="brix-runtime-tiny.txt"' },
    });
    if (url.pathname.startsWith('/slow/')) {
      const name = url.pathname.split('/').pop();
      if (!['a', 'b', 'c'].includes(name)) return new Response('Not found', { status: 404 });
      let remaining = 64 * 1024;
      const body = new ReadableStream({
        async pull(controller) {
          await new Promise(resolve => setTimeout(resolve, 250));
          const bytes = new Uint8Array(Math.min(128, remaining)).fill(65);
          controller.enqueue(bytes); remaining -= bytes.length;
          if (!remaining) controller.close();
        },
      });
      return new Response(body, { headers: {
        'Content-Type': 'application/octet-stream', 'Content-Length': String(remaining),
        'Content-Disposition': `attachment; filename="brix-runtime-${name}.txt"`,
      } });
    }
    if (url.pathname !== '/') return new Response('Not found', { status: 404 });
    return new Response(`<!doctype html><html lang="en"><meta charset="utf-8">
      <title>Brix Browser functional checks</title><h1>Controlled HTTPS fixture</h1>
      <p>This document remains visible when navigation has no new document.</p>
      <ul><li><a href="/tiny.txt">Download small text file</a></li>
      <li><a href="/no-content">No-content response</a></li>
      <li><a href="/blocked-redirect">Blocked plaintext redirect</a></li>
      <li><a href="/slow/a">Slow download A (64 KiB)</a></li>
      <li><a href="/slow/b">Slow download B (64 KiB)</a></li>
      <li><a href="/slow/c">Slow download C (64 KiB)</a></li></ul></html>`, {
      headers: { 'Content-Type': 'text/html; charset=utf-8',
        'Content-Security-Policy': "default-src 'none'; base-uri 'none'; frame-ancestors 'none'", 'Cache-Control': 'no-store' },
    });
  },
};
