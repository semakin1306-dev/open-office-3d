import * as T from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { GLTFLoader } from 'three/addons/loaders/GLTFLoader.js';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';
import { lighting, roomLights } from './lighting.js';
import { mountScreens } from './screens.js';
import { rooms as catalog } from './rooms.js';
import { connectOffice } from './adapter.js';
import rooms from './generated/plan.json';

const $ = (s) => document.querySelector(s);
const svg = (path) =>
  '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="' +
  path +
  '"/></svg>';
$('#list b').textContent = rooms.length;
const icons = {
  engineering: 'M3 5h18v14H3ZM7 9h3v6H7zm7 0h3v6h-3z',
  screen: 'M2 4H22V18H2ZM12 18v3M7 21h10M6 14v-3m5 3V7m5 7V9',
  social: 'M3 8h5l11-5v16L8 14H3ZM6 14l2 7h4l-2-6M22 9v4',
  cube: 'M12 2 22 7.5V17L12 22 2 17V7.5ZM2 7.5 12 13 22 7.5M12 13v9',
  ruler: 'M2 15 15 2l7 7L9 22ZM6 11l3 3m0-6 2 2m1-5 3 3',
  list: 'M4 5h1m0 7H4m0 7h1M10 5h10M10 12h10M10 19h10',
  in: 'M5 12h14M12 5v14',
  out: 'M5 12h14',
  left: 'M15 5l-7 7 7 7',
  right: 'M9 5l7 7-7 7',
  exit: 'M6 6l12 12M6 18 18 6',
  rotate: 'M20 5v6h-6m6 0a8 8 0 1 0-2 7',
  fit: 'M4 9V4h5m6 0h5v5m0 6v5h-5m-6 0H4v-5',
  tag: 'M3 4H21V17H11L6 21V17H3ZM7 9h10m-10 4h6',
  hq: 'm2 11 10-9 10 9M5 9v12h14V9M10 21v-7h4v7',
  alerts: 'M5 16v-6a7 7 0 1 1 14 0v6l2 2H3ZM10 21h4',
  orders: 'M3 7H21V20H3ZM8 7V4h8V7m-13 5h18m-9 0v2',
  product: 'M12 2 2 7l10 5 10-5ZM2 12l10 5 10-5M2 17l10 5 10-5',
  support: 'M3 16v-4a9 9 0 1 1 18 0v6q0 3-7 3M3 12h4v6H3ZM21 12h-4v6h4Z',
  library: 'M3 4H21V10H3ZM3 14H21V20H3ZM7 7h1m-1 10h1',
  radar: 'M21 12a9 9 0 1 1-9-9M17 12a5 5 0 1 1-5-5m0 5 9-9',
  knowledge: 'M12 6Q7 3 2 5V19Q7 17 12 20Q17 17 22 19V5Q17 3 12 6V20',
  clients: 'M15 7a4 4 0 1 1-8 0 4 4 0 1 1 8 0M3 21a8 8 0 0 1 16 0M18 4a4 4 0 0 1 0 7m1 3q4 1 4 6',
  sales: 'M3 19V5M3 19H21M6 14l5-5 4 3 6-7m0 5V5h-5',
  dev: 'm7 6-6 6 6 6m10-12 6 6-6 6M14 4l-4 16',
  qa: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0ZM8 12l3 3 6-6',
  finance: 'M20 8H4V5l14-2v5M4 8v12h16V8m0 4h-6v4h6',
  director: 'M4 19h16M3 6l5 5 4-7 4 7 5-5-2 10H5Z',
  events: 'M2 12h5l3-8 4 16 3-8h5',
  lounge: 'M3 8h14v6q0 5-5 5H8q-5 0-5-5ZM17 9h2a3 3 0 1 1 0 6h-2M7 3v2m5-2v2',
  meeting: 'M15 8a4 4 0 1 1-8 0 4 4 0 1 1 8 0ZM3 21a8 6 0 0 1 16 0M18 5q6 3 0 7m1 3q4 1 4 5',
};
for (const el of document.querySelectorAll('[data-icon]')) {
  el.insertAdjacentHTML('afterbegin', svg(icons[el.dataset.icon]));
  if (el.title) el.setAttribute('aria-label', el.title);
}

const canvas = $('canvas');
const scene = new T.Scene();
const renderer = new T.WebGLRenderer({ canvas, antialias: true, alpha: true });
renderer.setPixelRatio(Math.min(2, devicePixelRatio));
renderer.shadowMap.enabled = true;
renderer.shadowMap.type = T.PCFShadowMap;
renderer.shadowMap.autoUpdate = false;
const camera = new T.OrthographicCamera(-1, 1, 1, -1, 0.1, 220);
const sun = lighting(scene);
sun.shadow.mapSize.setScalar(Math.min(3072, renderer.capabilities.maxTextureSize));
const controls = new OrbitControls(camera, canvas);
controls.minZoom = 0.65;
controls.maxZoom = 6;
controls.maxPolarAngle = 1.34;
controls.zoomToCursor = true;
const materials = new T.MeshStandardMaterial({ vertexColors: true, roughness: 0.89 });
const loader = new GLTFLoader();
const assets = import.meta.glob('./generated/*.glb', { query: '?url', eager: true, import: 'default' });

// Bake the Sculta node transforms and colour slots once. One draw call per room.
async function model(id) {
  const gltf = await loader.loadAsync(assets['./generated/' + id + '.glb']);
  gltf.scene.updateMatrixWorld(true);
  const parts = [];
  gltf.scene.traverse((obj) => {
    if (!obj.isMesh) return;
    const g = obj.geometry.clone().applyMatrix4(obj.matrixWorld);
    const a = new Float32Array(g.attributes.position.count * 3);
    for (let i = 0; i < a.length; i += 3) obj.material.color.toArray(a, i);
    g.setAttribute('color', new T.BufferAttribute(a, 3));
    parts.push(g);
  });
  const mesh = new T.Mesh(mergeGeometries(parts), materials);
  mesh.name = id;
  mesh.castShadow = mesh.receiveShadow = true;
  scene.add(mesh);
  return mesh;
}
const fmt = (x) => x.toLocaleString('ru-RU', { maximumFractionDigits: 2 });
const size = (r) => fmt(r.w) + ' × ' + fmt(r.d) + ' м';
const area = (r) => fmt(r.w * r.d) + ' м²';
const report = $('#report');
function openReport() {
  if (!selected || flat) return;
  $('#report-title').textContent = selected.name;
  $('#screens').replaceChildren(...selected.walls.map((face) => face.material.map.image));
  report.classList.toggle('pair', selected.walls.length === 2);
  report.showModal();
}
const menu = $('nav');
const params = new URLSearchParams(location.search);
let selected = rooms.find((r) => r.id === params.get('room')),
  flat = params.has('plan'),
  labels = true,
  base;
const projection = new T.Vector3();
const center = new T.Vector3();

function draw() {
  if (!base) return;

  renderer.render(scene, camera);
  $('#zoom').textContent = Math.round(100 * camera.zoom) + '%';
  const ruler = $('#measure');
  ruler.hidden = !flat || !selected;
  if (!ruler.hidden) {
    const { x, z, w, d } = selected;
    const a = new T.Vector3(x - w / 2, 0, z - d / 2).project(camera);
    const b = new T.Vector3(x + w / 2, 0, z + d / 2).project(camera);
    Object.assign(ruler.style, {
      left: ((1 + a.x) * innerWidth) / 2 + 'px',
      top: ((1 - a.y) * innerHeight) / 2 + 'px',
      width: ((b.x - a.x) * innerWidth) / 2 + 24 + 'px',
      height: ((a.y - b.y) * innerHeight) / 2 + 24 + 'px',
    });
    ruler.firstElementChild.textContent = fmt(w) + ' м';
    ruler.lastElementChild.textContent = fmt(d) + ' м';
  }
  const pixels = (camera.zoom * innerWidth) / (camera.right - camera.left);
  const compact = pixels < (flat ? 22 : 17);
  $('#labels').classList.toggle('compact', compact);
  $('#labels').classList.toggle('measuring', flat);
  for (const r of rooms) {
    const el = r.label;
    el.hidden = !!selected || !labels;
    if (el.hidden) continue;
    projection.set(r.x, 0, r.z);
    if (flat) {
      if (innerWidth < innerHeight * 0.83) projection.x += r.w * 0.38;
      else projection.z += r.d * 0.415;
    } else {
      const angle = controls.getAzimuthalAngle();
      const front =
        0.41 *
        Math.min(
          r.w / Math.max(0.01, Math.abs(Math.sin(angle))),
          r.d / Math.max(0.01, Math.abs(Math.cos(angle))),
        );
      projection.x += Math.sin(angle) * front;
      projection.z += Math.cos(angle) * front;
    }
    projection.project(camera);
    el.style.left = ((projection.x + 1) * innerWidth) / 2 + 'px';
    el.style.top = ((1 - projection.y) * innerHeight) / 2 + 'px';
  }
}
function frame() {
  if (!base) return;
  renderer.setSize(innerWidth, innerHeight, false);
  const w = selected?.w ?? 67.1,
    d = selected?.d ?? 26.9;
  const portrait = innerWidth < innerHeight * 0.83 && !selected;
  const yaw = portrait
      ? Math.PI / 2
      : flat
        ? 0
        : selected
          ? selected.id === 'events'
            ? 0.36
            : 0.47
          : 0.686,
    pitch = flat ? Math.PI / 2 - 0.0001 : portrait ? 0.88 : 0.56;
  const width = w * Math.cos(yaw) + d * Math.sin(yaw);
  const height = (d * Math.cos(yaw) + w * Math.sin(yaw)) * Math.sin(pitch) + (flat ? 0 : 2.4);
  const short = innerHeight <= 540;
  const gap = flat && selected ? 45 : 0;
  const top = short ? 60 : (innerWidth <= 760 ? 114 : 74) + (selected ? 60 : 0),
    bottom = (short ? 62 : 78) + gap;

  const unit = Math.max(
    width / (innerWidth * 0.94 - 2 * gap),
    height / Math.max(160, innerHeight - top - bottom),
  );
  camera.zoom = 1;
  camera.left = -innerWidth * 0.5 * unit;
  camera.right = -camera.left;
  camera.top = (innerHeight + top - bottom) * 0.5 * unit;
  camera.bottom = camera.top - innerHeight * unit;
  camera.updateProjectionMatrix();
  center.set(selected?.x ?? 0, selected ? 1 : 0.35, selected?.z ?? 0);
  controls.target.copy(center);
  camera.position.setFromSphericalCoords(88, Math.PI / 2 - pitch, yaw).add(center);
  controls.enableRotate = !flat;
  controls.mouseButtons.LEFT = flat ? T.MOUSE.PAN : T.MOUSE.ROTATE;
  controls.touches.ONE = flat ? T.TOUCH.PAN : T.TOUCH.ROTATE;
  const span = selected ? Math.hypot(w, d) * 0.58 : 33;
  sun.target.position.copy(center);
  sun.position.copy(center).add(new T.Vector3(-15, 36, 19));
  Object.assign(sun.shadow.camera, {
    left: -span,
    right: span,
    top: span,
    bottom: -span,
    near: 0.1,
    far: 90,
  });
  sun.shadow.camera.updateProjectionMatrix();
  renderer.shadowMap.needsUpdate = true;
  controls.update();
  draw();
}
function show(room, plan = flat) {
  selected = room;
  flat = plan;
  const query = new URLSearchParams();
  $('#enlarge').hidden = !selected || flat;
  if (selected) query.set('room', selected.id);
  if (flat) query.set('plan', '1');
  if (location.protocol !== 'file:')
    history.replaceState(null, '', location.pathname + (query.size ? '?' + query : ''));
  toggleMenu(false);
  $('#scene').setAttribute('aria-pressed', String(!flat));
  $('#plan').setAttribute('aria-pressed', String(flat));
  $('#selection').hidden = !selected;
  $('#tag').hidden = !!selected;
  $('#rotate').hidden = flat;
  $('#hint').textContent = selected
    ? 'Esc · Весь офис'
    : flat
      ? 'Размеры комнат в метрах'
      : 'Выберите комнату для осмотра';
  if (selected) {
    $('#selection strong').textContent = selected.name;
    $('#selection span').textContent = size(selected) + '  ·  ' + area(selected);
  }
  base.visible = !selected;
  for (const r of rooms) {
    r.mesh.traverse((obj) => {
      if (obj.isPointLight) obj.visible = selected === r && !flat;
    });
    r.mesh.visible = !selected || selected === r;
    r.label.querySelector('span').textContent = flat
      ? size(r) + ' · ' + area(r)
      : r.label.querySelector('span').dataset.status || '';
  }
  frame();
}

function toggleMenu(open) {
  menu.hidden = !open;
  $('#list').setAttribute('aria-expanded', String(open));
}
function zoom(factor) {
  camera.zoom = T.MathUtils.clamp(camera.zoom * factor, controls.minZoom, controls.maxZoom);
  camera.updateProjectionMatrix();
  draw();
}
function step(n) {
  show(rooms[(rooms.indexOf(selected) + n + rooms.length) % rooms.length]);
}
async function boot() {
  await Promise.all(
    rooms.map(async (r) => {
      [r.name, r.shortName] = catalog[r.id];
      const entry = document.createElement('button');
      entry.style.setProperty('--accent', r.color);
      const areaLabel = document.createElement('span');
      areaLabel.textContent = area(r);
      entry.append(document.createElement('i'), r.name, areaLabel);
      entry.onclick = () => show(r);
      menu.append(entry);
      r.label = document.createElement('button');
      r.label.className = 'label';
      r.label.dataset.size = size(r);
      r.label.setAttribute('aria-label', r.name);
      r.label.title = r.name + ' · ' + size(r);
      r.label.style.setProperty('--accent', r.color);
      const icon = document.createElement('i');
      icon.innerHTML = svg(icons[r.id] ?? icons.cube);
      const caption = document.createElement('div');
      caption.append(r.shortName, document.createElement('span'));
      r.label.append(icon, caption);
      r.label.onclick = () => show(r);
      r.label.hidden = true;
      $('#labels').append(r.label);
      r.mesh = await model(r.id);
      r.mesh.position.set(r.x, 0, r.z);
      mountScreens(r);
      roomLights(r);
    }),
  );
  base = await model('base');
  connectOffice(rooms, draw);
  $('#enlarge').onclick = openReport;
  $('#loading').hidden = true;
  show(selected, flat);
  let pending = false;
  controls.addEventListener('change', () => {
    if (!pending)
      requestAnimationFrame(() => {
        pending = false;
        draw();
      });
    pending = true;
  });
  window.addEventListener('resize', frame);
  $('#list').onclick = () => toggleMenu(menu.hidden);
  document.addEventListener('pointerdown', (e) => {
    if (!menu.hidden && !e.target.closest('nav,#list,canvas')) toggleMenu(false);
  });
  $('#exit').onclick = () => show();
  $('#prev').onclick = () => step(-1);
  $('#next').onclick = () => step(1);
  $('#scene').onclick = () => show(selected, false);
  $('#plan').onclick = () => show(selected, true);
  $('#in').onclick = () => zoom(1.25);
  $('#out').onclick = () => zoom(0.8);
  $('#zoom').onclick = () => zoom(1 / camera.zoom);
  $('#fit').onclick = frame;
  $('#tag').onclick = () => {
    labels = !labels;
    $('#tag').setAttribute('aria-pressed', String(labels));
    draw();
  };
  $('#rotate').onclick = () => {
    camera.position
      .sub(controls.target)
      .applyAxisAngle(new T.Vector3(0, 1, 0), Math.PI / 2)
      .add(controls.target);
    controls.update();
  };
  window.addEventListener('keydown', (e) => {
    if ($('dialog[open]')) return;
    if (e.key === 'Escape') {
      if (!menu.hidden) toggleMenu(false);
      else show();
    }
    if (selected && e.key === 'ArrowRight') step(1);
    if (selected && e.key === 'ArrowLeft') step(-1);
  });
  const ray = new T.Raycaster();
  let start = null;
  canvas.addEventListener('pointercancel', () => {
    start = null;
  });
  canvas.addEventListener('pointerdown', (e) => {
    start = e.isPrimary && menu.hidden ? e : null;
    toggleMenu(false);
  });
  canvas.addEventListener('pointerup', (e) => {
    if (
      !start ||
      (flat && selected) ||
      e.button !== 0 ||
      Math.hypot(e.clientX - start.clientX, e.clientY - start.clientY) > 5
    )
      return;
    ray.setFromCamera(
      { x: (e.clientX / innerWidth) * 2 - 1, y: 1 - (e.clientY / innerHeight) * 2 },
      camera,
    );
    if (selected) {
      if (ray.intersectObjects(selected.walls, false).length) openReport();
      return;
    }
    const hit = ray.intersectObjects(
      rooms.map((r) => r.mesh),
      false,
    )[0];
    if (hit) show(rooms.find((r) => r.mesh === hit.object));
  });
}
boot().catch((err) => {
  $('#loading').textContent = 'Не удалось открыть модели';
  console.error(err);
});
