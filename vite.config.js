import { defineConfig } from 'vite';
import { WebSocketServer } from 'ws';
import { sample } from './demo.js';

const path = '/api/office/v1';
function exampleFeed() {
  return {
    name: 'synthetic-office-feed',
    configureServer(server) {
      const snapshot = () => JSON.stringify(sample(Math.floor(Date.now() / 5000)));
      server.middlewares.use((req, res, next) => {
        if (req.method !== 'GET' || req.url !== path) return next();
        res.writeHead(200, { 'Content-Type': 'application/json', 'Cache-Control': 'no-store' });
        res.end(snapshot());
      });
      const ws = new WebSocketServer({ noServer: true, maxPayload: 1024 });
      server.httpServer.on('upgrade', (req, socket, head) => {
        if (req.url !== path + '/stream') return;
        if (req.headers.origin !== 'http://' + req.headers.host) return socket.destroy();
        ws.handleUpgrade(req, socket, head, (client) => {
          client.on('error', () => client.terminate());
          client.send(snapshot());
          const interval = setInterval(() => client.send(snapshot()), 5000);
          client.once('close', () => clearInterval(interval));
        });
      });
      server.httpServer.once('close', () => ws.close());
    },
  };
}
export default defineConfig(({ mode }) => ({
  base: './',
  server: { host: '127.0.0.1' },
  plugins: mode === 'example' ? [exampleFeed()] : [],
}));
