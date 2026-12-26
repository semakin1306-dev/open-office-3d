import * as T from 'three';

// Shared warm key, skylight and cool grazing light. Only the key draws a shadow map.
export function lighting(scene) {
  const sun = new T.DirectionalLight('#ffebcf', 2.03);
  sun.castShadow = true;
  sun.shadow.bias = -0.00015;
  sun.shadow.normalBias = 0.012;
  const rim = new T.DirectionalLight('#b7dcff', 1.33);
  rim.position.set(6, 4, -7);
  scene.add(new T.HemisphereLight('#f0f7ff', '#b3c2f6', 1.26), sun, sun.target, rim);
  return sun;
}

// Keep local lights out of the full-floor shader. Each room uses one warm lamp,
// its display spill and an accent on the main prop, only while in focus.
export function roomLights(room) {
  const { w, d, mesh, id, color } = room;
  const light = (tint, watts, range, x, y, z) => {
    const source = new T.PointLight(tint, watts, range, 2);
    source.position.set(x, y, z);
    mesh.add(source);
  };
  const lampZ = -d / 2 + (id === 'events' ? 1.37 : 0.64);
  light('#ffd078', 5, 4, w / 2 - 0.5, 2.035, lampZ);
  const halo = new T.Sprite(glow());
  halo.scale.setScalar(1.43);
  halo.position.set(w / 2 - 0.5, 2.27, lampZ);
  halo.raycast = () => {};
  mesh.add(halo);
  const wall = room.walls[0];
  light('#78ceff', 2.4, 3.8, wall.position.x, 2.13, wall.position.z + 0.66);
  const highlights = {
    events: ['#33c7ff', 0, 2.8, 2],
    clients: ['#57ffd6', -1.72, 2.48, 1.24],
    hq: ['#62f2ff', -1, 2.64, 1.52],
    alerts: ['#ff5e38', 2.47, 2.38, 1.35],
    lounge: ['#ffab4a', 2.84, 2.4, -1.89],
    director: ['#ffbb6c', -1.6, 2.73, 0.51],
    knowledge: ['#ffcd97', 1.151, 2.01, 1.596],
    qa: ['#9beaff', 1.4, 1.69, 1.68],
    radar: ['#66ffd2', -1, 1.72, 0.88],
    library: ['#78cfff', -1.38, 1.54, 1.14],
    dev: ['#52ffc9', -1.74, 2.26, 0],
  };
  const [tint, x, y, z] = highlights[id] ?? [color, 0, 2.18, 0.38];
  if (id === 'social') light('#ffd1ed', 4.6, 3.5, -2.14, 2.45, 1.28);
  else light(tint, 4.2, 3.5, x, y, z);
  mesh.traverse((obj) => {
    if (obj.isPointLight) obj.visible = false;
  });
}

let diffuser;
function glow() {
  if (!diffuser) {
    const c = document.createElement('canvas');
    c.width = c.height = 128;
    const g = c.getContext('2d');
    const fill = g.createRadialGradient(64, 64, 0, 64, 64, 64);
    fill.addColorStop(0, 'rgba(255,230,161,.68)');
    fill.addColorStop(0.4, 'rgba(255,193,90,.18)');
    fill.addColorStop(1, 'rgba(255,177,73,0)');
    g.fillStyle = fill;
    g.fillRect(0, 0, 128, 128);
    const map = new T.CanvasTexture(c);
    map.colorSpace = T.SRGBColorSpace;
    diffuser = new T.SpriteMaterial({
      map,
      transparent: true,
      depthWrite: false,
      blending: T.AdditiveBlending,
    });
  }
  return diffuser;
}
