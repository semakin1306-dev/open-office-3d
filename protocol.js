// Full snapshots replace all earlier values. Never retain unknown fields.
const text = (v, max = 36) =>
  typeof v === 'string' &&
  v.length <= max &&
  v.trim().length > 0 &&
  !/[\u0000-\u001f\u007f-\u009f\u202a-\u202e\u2066-\u2069]/u.test(v);
const amount = (v) => Number.isFinite(v) && Math.abs(v) <= Number.MAX_SAFE_INTEGER;
function board(b) {
  if (!b || !text(b.title) || !text(b.metric) || !amount(b.value)) return null;
  if (b.unit != null && b.unit !== '' && !text(b.unit, 10)) return null;
  if (
    !Array.isArray(b.rows) ||
    b.rows.length !== 3 ||
    !b.rows.every((r) => Array.isArray(r) && text(r[0]) && amount(r[1]))
  )
    return null;
  return {
    title: b.title,
    metric: b.metric,
    value: b.value,
    unit: b.unit ?? '',
    rows: b.rows.map(([label, n]) => [label, n]),
  };
}
export function normalize(input, layout, now = Date.now()) {
  const time = Date.parse(input?.updatedAt);
  if (
    input?.version !== 1 ||
    !input.rooms ||
    typeof input.rooms !== 'object' ||
    Array.isArray(input.rooms) ||
    typeof input.updatedAt !== 'string' ||
    !Number.isFinite(time) ||
    time > now + 30000 ||
    time <= now - 120000
  )
    return null;
  const rooms = Object.create(null);
  for (const { id, count } of layout) {
    const panels = input.rooms[id];
    rooms[id] = Array.from({ length: count }, (_, i) => (Array.isArray(panels) ? board(panels[i]) : null));
  }
  return { time, rooms };
}
