import { normalize } from './protocol.js';
import { sample } from './demo.js';

const format = (n) => n.toLocaleString('ru-RU', { maximumFractionDigits: 2 });
const total = (b) => format(b.value) + (b.unit ? ' ' + b.unit : '');
function paint(face, b, accent, tag) {
  const map = face.material.map;
  const canvas = map.image;
  const ctx = canvas.getContext('2d');
  ctx.setTransform(canvas.width / 1200, 0, 0, canvas.height / 600, 0, 0);
  function rect(x, y, w, h, color) {
    ctx.fillStyle = color;
    ctx.fillRect(x, y, w, h);
  }
  function label(text, x, y, size, color, width, align = 'left') {
    ctx.fillStyle = color;
    ctx.font = 'bold ' + size + 'px system-ui, sans-serif';
    ctx.textAlign = align;
    ctx.fillText(text, x, y, width);
  }
  rect(0, 0, 1200, 600, '#101d33');
  rect(0, 0, 1200, 125, '#243553');
  rect(0, 0, 14, 125, accent);
  label(b?.title ?? 'Нет данных', 47, 85, 66, '#f1f6ff', 815);
  label(tag, 1150, 80, 40, '#b7cee7', 250, 'right');
  if (b) {
    rect(36, 172, 438, 372, '#1c2e48');
    rect(36, 172, 438, 10, accent);
    label(b.metric, 66, 277, 49, '#b9c9e6', 375);
    label(total(b), 61, 440, 116, '#ffffff', 380);
    const max = Math.max(1, ...b.rows.map(([, v]) => Math.abs(v)));
    b.rows.forEach(([name, n], i) => {
      const y = 233 + 138 * i;
      const tint = ['#71e6c0', '#8fc6ff', '#ffd07f'][i];
      label(name, 528, y, 48, '#ecf2ff', 407);
      label(format(n), 1158, y, 51, tint, 205, 'right');
      rect(528, y + 34, 630, 14, '#2c415f');
      rect(528, y + 34, (630 * Math.abs(n)) / max, 14, tint);
    });
  }
  map.needsUpdate = true;
}

export function connectOffice(rooms, draw) {
  const layout = rooms.map((r) => ({ id: r.id, count: r.walls.length }));
  const mode = import.meta.env.MODE;
  const example = mode === 'example';
  const live = example || mode === 'socket' || mode === 'http';
  const endpoint = '/api/office/v1';
  let expiry,
    retry,
    socket,
    stopped = false;
  const render = (snapshot, tag) => {
    clearTimeout(expiry);
    const data = normalize(snapshot, layout);
    const source = data ? tag : 'Нет связи';
    const panels = data ? Object.values(data.rooms).flat() : [];
    document.getElementById('feed-status').textContent = panels.includes(null)
      ? source + ' · неполные данные'
      : source;
    for (const room of rooms) {
      const boards = data?.rooms[room.id] ?? [];
      const first = boards[0];
      const span = room.label.querySelector('span');
      span.dataset.status = first ? first.metric + ' · ' + total(first) : 'Нет данных';
      if (!document.getElementById('labels').classList.contains('measuring'))
        span.textContent = span.dataset.status;
      room.walls.forEach((face, i) => paint(face, boards[i], room.color, source));
      room.desks.forEach((face, i) => paint(face, boards[i % room.walls.length], room.color, source));
    }
    draw();
    if (data && live) expiry = setTimeout(() => render(null), Math.max(1, data.time + 120000 - Date.now()));
  };
  function accept(raw, tag) {
    try {
      render(raw.length <= 65536 ? JSON.parse(raw) : null, tag);
    } catch {
      render(null);
    }
  }
  async function poll() {
    try {
      const response = await fetch(endpoint, {
        cache: 'no-store',
        redirect: 'error',
        signal: AbortSignal.timeout(8000),
      });
      if (!response.ok) throw Error();
      const raw = await response.text();
      if (!stopped) accept(raw, 'HTTP');
    } catch {
      if (!stopped) render(null);
    }
    if (!stopped) retry = setTimeout(poll, 15000);
  }
  function subscribe() {
    const url = new URL(endpoint + '/stream', location.origin);
    url.protocol = location.protocol === 'https:' ? 'wss:' : 'ws:';
    socket = new WebSocket(url);
    socket.onmessage = (event) => accept(event.data, example ? 'Демо WS' : 'WebSocket');
    socket.onerror = () => socket.close();
    socket.onclose = () => {
      if (stopped) return;
      render(null);
      retry = setTimeout(subscribe, 4000);
    };
  }
  if (!live) render(sample(), 'Демо');
  else {
    render(null);
    if (mode === 'http') poll();
    else subscribe();
  }
  return () => {
    stopped = true;
    clearTimeout(expiry);
    clearTimeout(retry);
    socket?.close();
  };
}
