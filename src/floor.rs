//! Local, synthetic rectangular floor study. One unit = one metre, +Y up.
use std::{f32::consts::TAU, fs, path::Path};

const INK: u32 = 0x17203b;
const STEEL: u32 = 0x465575;
const MILK: u32 = 0xf5f2e9;
const WOOD: u32 = 0xffc182;
const ICE: u32 = 0x72faff;
const MINT: u32 = 0x3cf0ac;
const SUN: u32 = 0xffbf39;
const PINK: u32 = 0xff5779;
const BLUE: u32 = 0x477aff;

type Point = [f32; 3];
use std::{fmt::Write, io, process::Command};
#[path = "details.rs"]
mod details;
#[path = "development.rs"]
mod development;
#[path = "props.rs"]
mod props;
#[path = "rooms.rs"]
mod rooms;
#[path = "social.rs"]
mod social;

struct Model {
    source: String,
    displays: Vec<String>,
    parts: usize,
    accent: u32,
    origin: [f32; 2],
    angle: f32,
    elevation: f32,
}

impl Model {
    fn new(accent: u32) -> Self {
        Self {
            source: "units(\"m\")\n".into(),
            parts: 0,
            displays: Vec::new(),
            accent,
            origin: [0., 0.],
            angle: 0.,
            elevation: 0.,
        }
    }
    // Local +Y up, +Z towards the front. Sculta exports its Z-up model back to glTF Y-up.
    fn world(&self, [x, y, z]: Point) -> Point {
        let (s, c) = (self.angle * TAU / 4.).sin_cos();
        [
            self.origin[0] + c * x + s * z,
            y + self.elevation,
            self.origin[1] - s * x + c * z,
        ]
    }
    fn point(&self, p: Point) -> String {
        let [x, y, z] = self.world(p);
        format!("{x:.5},{:.5},{y:.5}", -z)
    }
    // Same transform as the solid bezel. Mount the canvas just outside its front face.
    fn display(&mut self, kind: &str, p: Point, w: f32, h: f32) {
        let [x, y, z] = self.world(p);
        let yaw = self.angle * TAU / 4.;
        self.displays.push(format!(
            r#"{{"kind":"{kind}","x":{x:.5},"y":{y:.5},"z":{z:.5},"yaw":{yaw},"w":{w},"h":{h}}}"#
        ));
    }
    fn raised(&mut self, elevation: f32, draw: impl FnOnce(&mut Self)) {
        let saved = self.elevation;
        self.elevation += elevation;
        draw(self);
        self.elevation = saved;
    }
    fn place(&mut self, x: f32, z: f32, turns: f32, draw: impl FnOnce(&mut Self)) {
        let (origin, angle) = (self.origin, self.angle);
        let (s, c) = (angle * TAU / 4.).sin_cos();
        self.origin = [origin[0] + c * x + s * z, origin[1] + c * z - s * x];
        self.angle += turns;
        draw(self);
        self.origin = origin;
        self.angle = angle;
    }
    fn emit(&mut self, c: u32, shape: String) {
        let channel = |shift: u32| ((c >> shift) & 255) as f32 / 255.;
        writeln!(
            self.source,
            "part_{} = {} | mat(\"m{c:06x}\",color=({:.5},{:.5},{:.5}),roughness=0.8)",
            self.parts,
            shape,
            channel(16),
            channel(8),
            channel(0)
        )
        .unwrap();
        self.parts += 1;
    }
    fn shape(&mut self, c: u32, p: Point, mut shape: String) {
        if self.angle != 0. {
            write!(shape, " | rot(0,0,{})", self.angle * 90.).unwrap();
        }
        self.emit(c, format!("{shape} | move({})", self.point(p)))
    }
    fn block(&mut self, c: u32, p: Point, d: Point) {
        self.bevel(c, p, d, 0.)
    }
    fn bevel(&mut self, c: u32, p: Point, [w, h, d]: Point, r: f32) {
        let mut shape = format!("box({w},{d},{h})");
        if r > 0. {
            write!(shape, " | bevel(all,{r})").unwrap();
        }
        self.shape(c, p, shape)
    }
    fn rod(&mut self, c: u32, a: Point, b: Point, r: f32) {
        self.emit(
            c,
            format!(
                "tube([({}),({})],r={r},segs=8)",
                self.point(a),
                self.point(b)
            ),
        )
    }
    fn drum(&mut self, c: u32, p: Point, r: f32, h: f32) {
        self.shape(c, p, format!("cyl({r},{h},segs=20)"))
    }
    fn ball(&mut self, c: u32, p: Point, r: f32) {
        self.shape(c, p, format!("icosphere({r},subdiv=1)"))
    }
    fn export(&self, dir: &Path, id: &str) -> io::Result<()> {
        let path = dir.join(format!("{id}.sculta"));
        fs::write(&path, &self.source)?;
        let out = Command::new(std::env::var_os("SCULTA").unwrap_or_else(|| "sculta".into()))
            .args(["eval", "--scene", "--strict", "--no-fs", "--out"])
            .arg(dir.join(format!("{id}.glb")))
            .arg(path)
            .output()?;
        if !out.status.success() {
            return Err(io::Error::other(format!(
                "{id}: {}",
                String::from_utf8_lossy(&out.stderr)
            )));
        }
        println!("{id}: {} parts", self.parts);
        Ok(())
    }
}
struct Room {
    id: &'static str,
    x: f32,
    z: f32,
    w: f32,
    d: f32,
    color: u32,
}

fn plan() -> Vec<Room> {
    let mut rooms = Vec::new();
    for (z, row) in [
        (
            -9.,
            vec![
                ("hq", 0x418cff),
                ("alerts", 0xfc6555),
                ("orders", 0xff8e32),
                ("product", 0x9264ef),
                ("support", 0x10baaf),
                ("library", 0x596aeb),
            ],
        ),
        (
            9.,
            vec![
                ("radar", 0x10bed8),
                ("knowledge", 0xc68a62),
                ("sales", 0xffb523),
                ("clients", 0x119b84),
                ("dev", 0x21c57c),
                ("qa", 0xed589a),
                ("finance", 0x20b2cf),
            ],
        ),
    ] {
        for (i, (id, color)) in row.into_iter().enumerate() {
            rooms.push(Room {
                id,
                x: if z > 0. {
                    (i as f32 - 3.) * 9.6
                } else {
                    (i as f32 - 2.5) * 11.6
                },
                z,
                w: if id == "clients" { 8.4 } else { 6.8 },
                d: 7.,
                color,
            });
        }
    }
    for (id, x, w, color) in [
        ("director", -28.6, 8., 0x9168e4),
        ("events", -16.3, 14.2, 0x3278df),
        ("social", -4., 8., 0xc049ad),
        ("engineering", 5.2, 8., 0x5976e9),
        ("lounge", 16.7, 12.6, 0xff9451),
        ("meeting", 28.4, 8.4, 0x6878f1),
    ] {
        rooms.push(Room {
            id,
            x,
            z: 0.,
            w,
            d: 8.,
            color,
        });
    }
    rooms
}

pub fn generate(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let mut list = Vec::new();
    for room in plan() {
        let Room {
            id,
            x,
            z,
            w,
            d,
            color,
        } = room;
        let model = room.build();
        model.export(dir, id)?;
        let displays = model.displays.join(",");
        list.push(format!(
            r##"{{"id":"{id}","x":{x},"z":{z},"w":{w},"d":{d},"color":"#{color:06x}","displays":[{displays}]}}"##
        ));
    }
    let mut base = Model::new(BLUE);
    base.bevel(0x171f39, [0., -0.65, 0.], [67.0, 0.74, 26.8], 0.18);
    base.bevel(0x859be8, [0., -0.33, 0.], [67.04, 0.12, 26.84], 0.04);
    base.bevel(0x364269, [0., -0.24, 0.], [66.9, 0.16, 26.7], 0.065);
    for x in -33..34 {
        base.block(0x404c70, [x as f32, -0.16, 0.], [0.022, 0.008, 26.5]);
    }
    for z in -13..14 {
        base.block(0x404c70, [0., -0.16, z as f32], [66.7, 0.008, 0.022]);
    }
    // Central islands in the wider cross aisles, leaving both sides passable.
    for z in [-9., 9.] {
        let row: Vec<_> = plan().into_iter().filter(|room| room.z == z).collect();
        for pair in row.windows(2) {
            let x = (pair[0].x + pair[0].w / 2. + pair[1].x - pair[1].w / 2.) / 2.;
            base.bevel(0x1d2947, [x, 0.06, z], [0.61, 0.45, 3.8], 0.06);
            base.block(0x7d99d8, [x, 0.26, z], [0.64, 0.064, 3.71]);
            for i in -4..=4 {
                base.ball(
                    if i % 2 == 0 { 0x279c71 } else { 0x50c375 },
                    [x, 0.41, z + i as f32 * 0.4],
                    0.266,
                );
            }
        }
    }
    base.export(dir, "base")?;
    fs::write(dir.join("plan.json"), format!("[{}]", list.join(",\n")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_modules_fit_with_aisles() {
        let rooms = plan();
        assert_eq!(rooms.len(), 19);
        for (i, room) in rooms.iter().enumerate() {
            assert!(room.x.abs() + room.w / 2. <= 32.7);
            assert!(room.z.abs() + room.d / 2. <= 13.);
            for other in &rooms[..i] {
                assert_ne!(other.id, room.id);
                let gap_x = (room.x - other.x).abs() - (room.w + other.w) / 2.;
                let gap_z = (room.z - other.z).abs() - (room.d + other.d) / 2.;
                assert!(gap_x.max(gap_z) >= 1.19, "{} and {}", room.id, other.id);
            }
        }
    }

    #[test]
    fn nested_placement_restores_the_parent_transform() {
        let mut m = Model::new(BLUE);
        m.place(2., 1., 1., |m| {
            m.place(0., 2., -1., |m| {
                assert_eq!(m.point([1., 2., 3.]), "5.00000,-4.00000,2.00000");
            });
            assert_eq!(m.point([0., 2., 0.]), "2.00000,-1.00000,2.00000");
        });
        assert_eq!(m.point([1., 2., 3.]), "1.00000,-3.00000,2.00000");
    }
}
