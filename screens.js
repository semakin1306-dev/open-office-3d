import { CanvasTexture, Mesh, MeshBasicMaterial, PlaneGeometry, SRGBColorSpace } from 'three';

const dimensions = { wall: [1200, 600], desk: [440, 236], app: [390, 770], tally: [450, 100] };

// The product kiosk and studio sign are decorative surfaces.
function sign(canvas, kind) {
  const ctx = canvas.getContext('2d');
  ctx.fillStyle = '#0e192d';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.font = 'bold 57px system-ui, sans-serif';
  if (kind === 'tally') {
    ctx.fillStyle = '#ff829c';
    ctx.fillText('●  СТУДИЯ', 60, 69);
    return;
  }
  ctx.fillStyle = '#d5b9ff';
  ctx.fillText('Каталог', 30, 82);
  ['#ff829c', '#55ecb0', '#74caff'].forEach((accent, i) => {
    const y = 117 + i * 201;
    ctx.fillStyle = '#243553';
    ctx.fillRect(24, y, 342, 179);
    ctx.fillStyle = accent;
    ctx.fillRect(44, y + 22, 111, 135);
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(180, y + 29, 156, 22);
    ctx.fillStyle = '#74caff';
    ctx.fillRect(180, y + 75, 121, 13);
    ctx.fillRect(180, y + 123, 83, 13);
  });
}

export function mountScreens(room) {
  room.walls = [];
  room.desks = [];
  for (const display of room.displays) {
    const { kind, x, y, z, w, h, yaw } = display;
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = dimensions[kind];
    const map = new CanvasTexture(canvas);
    map.colorSpace = SRGBColorSpace;
    map.anisotropy = 4;
    const face = new Mesh(new PlaneGeometry(w, h), new MeshBasicMaterial({ map, toneMapped: false }));
    face.position.set(x, y, z);
    face.rotation.y = yaw;
    room.mesh.add(face);
    if (kind === 'wall') {
      canvas.setAttribute('aria-label', room.name + ' · экран ' + (room.walls.length + 1));
      room.walls.push(face);
    } else if (kind === 'desk') room.desks.push(face);
    else sign(canvas, kind);
  }
}
