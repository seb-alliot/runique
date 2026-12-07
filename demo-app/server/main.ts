import { createServer, type IncomingMessage } from 'node:http';
import { timingSafeEqual } from 'node:crypto';

const secret = Buffer.from(process.env.RUNIQUE_PROXY_SECRET ?? '');

// True only for a request forwarded by Runique: compared in constant time,
// so the answer's timing tells nothing about the secret.
function fromRunique(req: IncomingMessage): boolean {
  const sent = Buffer.from(String(req.headers['x-runique-proxy-secret'] ?? ''));
  return secret.length > 0 && sent.length === secret.length && timingSafeEqual(sent, secret);
}

function user(req: IncomingMessage) {
  const id = req.headers['x-runique-user-id'];
  if (!id) return null;
  return {
    id: String(id),
    username: decodeURIComponent(String(req.headers['x-runique-username'] ?? '')),
    rank: String(req.headers['x-runique-rank'] ?? ''),
  };
}

const server = createServer((req, res) => {
  if (!fromRunique(req)) {
    res.writeHead(403).end();
    return;
  }
  res.writeHead(200, { 'Content-Type': 'application/json' });
  res.end(JSON.stringify({ path: req.url, method: req.method, user: user(req) }));
});

server.listen(Number(process.env.RUNIQUE_PROXY_PORT), '127.0.0.1');

// Runique stops (or is killed): stdin closes. Finish the requests in flight,
// then quit.
process.stdin.on('close', () => server.close(() => process.exit(0)));
process.stdin.resume();
