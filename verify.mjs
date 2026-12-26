import assert from 'node:assert/strict';
import { readFile, readdir } from 'node:fs/promises';
import { Box3, Vector3 } from 'three';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { rooms } from './rooms.js';

const dir = new URL('./generated/', import.meta.url);
const file = (name) => new URL(name, dir);
const plan = JSON.parse(await readFile(file('plan.json'), 'utf8'));
assert.deepEqual(plan.map((r) => r.id).sort(), Object.keys(rooms).sort());
const assets = [...Object.keys(rooms), 'base'].map((id) => id + '.glb');
const files = (await readdir(dir)).filter((name) => !name.endsWith('.sculta'));
assert.deepEqual(files.sort(), [...assets, 'plan.json'].sort());
for (const [i, room] of plan.entries()) {
  assert.deepEqual(Object.keys(room).sort(), ['color', 'd', 'displays', 'id', 'w', 'x', 'z']);
  assert.match(room.id, /^[a-z][a-z0-9_]*$/);
  assert.match(room.color, /^#[a-f0-9]{6}$/);
  assert.ok([room.x, room.z, room.w, room.d].every(Number.isFinite));
  assert.ok(Math.abs(room.x) + room.w / 2 < 33.5 && Math.abs(room.z) + room.d / 2 < 13.4, room.id);
  for (const other of plan.slice(0, i)) {
    const gapX = Math.abs(other.x - room.x) - (room.w + other.w) / 2;
    const gapZ = Math.abs(other.z - room.z) - (room.d + other.d) / 2;
    assert.ok(Math.max(gapX, gapZ) >= 1.19, room.id + ' overlaps ' + other.id);
  }
  assert.ok(
    room.displays.some((d) => d.kind === 'wall'),
    room.id,
  );
  for (const d of room.displays) {
    assert.deepEqual(Object.keys(d).sort(), ['h', 'kind', 'w', 'x', 'y', 'yaw', 'z']);
    assert.ok(['wall', 'desk', 'app', 'tally'].includes(d.kind));
    assert.ok([d.x, d.y, d.z, d.w, d.h, d.yaw].every(Number.isFinite));
    assert.ok(
      d.w > 0 && d.h > 0 && d.y > 0 && Math.abs(d.x) < room.w / 2 && Math.abs(d.z) < room.d / 2,
      room.id,
    );
  }
}

// Check metadata and embedded buffers before passing any file to the loader.
// A regenerated model may contain only local geometry and solid material colours.
function validate(bytes, id) {
  assert.equal(bytes.toString('ascii', 0, 4), 'glTF');
  assert.equal(bytes.readUInt32LE(4), 2);
  assert.equal(bytes.readUInt32LE(8), bytes.length);
  assert.equal(bytes.toString('ascii', 16, 20), 'JSON');
  const end = 20 + bytes.readUInt32LE(12);
  const json = JSON.parse(bytes.toString('utf8', 20, end), (key, value) => {
    if (typeof value === 'string')
      assert.match(
        value,
        /^(?:part_\d+|m[\da-f]{6}|VEC3|SCALAR|m|(?:sculta-core )?\d+\.\d+\.\d+|2\.0|origin)$/,
        id,
      );
    return value;
  });
  assert.deepEqual(Object.keys(json).sort(), [
    'accessors',
    'asset',
    'bufferViews',
    'buffers',
    'materials',
    'meshes',
    'nodes',
    'scene',
    'scenes',
  ]);
  assert.match(json.asset.generator, /^sculta-core /);
  assert.equal(json.asset.extras.sculta_unit, 'm');
  assert.equal(json.buffers.length, 1);
  assert.equal(json.buffers[0].uri, undefined);
  assert.equal(bytes.readUInt32LE(end + 4), 0x004e4942);
  assert.equal(end + 8 + bytes.readUInt32LE(end), bytes.length);
  assert.equal(Math.ceil(json.buffers[0].byteLength / 4) * 4, bytes.readUInt32LE(end));
  for (const node of json.nodes) {
    assert.equal(node.extras.sculta.watertight, true, id);
    assert.equal(node.extras.sculta.non_manifold_edges, 0, id);
  }
  return json.nodes.length;
}

const loader = new GLTFLoader();
let count = 0;
for (const { id, w, d } of [...plan, { id: 'base', w: 67.04, d: 26.84 }]) {
  const bytes = await readFile(file(id + '.glb'));
  count += validate(bytes, id);
  const { scene } = await loader.parseAsync(
    bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength),
    '',
  );
  const size = new Box3().setFromObject(scene, true).getSize(new Vector3());
  assert.ok(Math.abs(size.x - w) < 0.001 && Math.abs(size.z - d) < 0.001, id + ' ' + size.toArray());
  assert.ok(size.y > 0 && size.y < 5, id);
}
console.log('Verified', plan.length, 'rooms and base,', count, 'parts');
