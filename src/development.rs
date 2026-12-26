use super::*;

// Dark glass behind the canvas faces.
const BUILD: u32 = 0x101e36;
const SPRINT: u32 = 0x111f36;
const EDITORS: [u32; 4] = [0x102234, 0x102235, 0x102236, 0x102237];
const FRAME: u32 = 0x121b31;
const TEAL: u32 = 0x154552;

impl Model {
    pub(super) fn development(&mut self) {
        // Two floor mats leave a clear central aisle.
        for x in [-0.98, 1.59] {
            self.bevel(0x169b78, [x, 0.017, 0.41], [2.05, 0.018, 4.76], 0.005);
            for z in [-1.89, 2.7] {
                self.block(0x55efb0, [x, 0.029, z], [1.84, 0.005, 0.021]);
            }
        }
        self.dev_wall();
        for z in [-0.9, 0.05] {
            self.place(-2.87, z, 1., |m| {
                m.server();
                for j in 0..8 {
                    m.block(
                        STEEL,
                        [0., 1.61 + j as f32 * 0.058, -0.403],
                        [0.6, 0.023, 0.016],
                    );
                }
                for x in [-0.406, 0.406] {
                    m.block(0x34e6e2, [x, 1.18, 0.408], [0.018, 2., 0.018]);
                }
                for i in -3..=3 {
                    m.block(STEEL, [i as f32 * 0.088, 2.307, 0.], [0.042, 0.014, 0.51]);
                }
            });
        }
        for i in 0..4 {
            let x = if i % 2 == 0 { -0.98 } else { 1.59 };
            let z = if i < 2 { -1.04 } else { 1.24 };
            self.place(x, z, 0., |m| m.dev_station(i));
        }
    }

    fn dev_wall(&mut self) {
        // Twin display rail with concealed cable and equipment storage.
        self.bevel(TEAL, [0., 1.43, -3.02], [4.56, 2.85, 0.18], 0.035);
        // The reverse side remains visible on camera rotation.
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                self.rod(
                    ICE,
                    [0.95 * s, 1.82, -3.123],
                    [0.53 * s, 1.82 + t * 0.41, -3.123],
                    0.057,
                );
            }
            for i in 0..6 {
                self.block(
                    STEEL,
                    [s * 1.72, 1.41 + i as f32 * 0.15, -3.118],
                    [0.58, 0.053, 0.025],
                );
            }
        }
        self.rod(MINT, [-0.22, 2.38, -3.123], [0.22, 1.26, -3.123], 0.062);
        self.block(MINT, [0., 2.83, -2.91], [4.44, 0.023, 0.04]);
        self.bevel(0x273652, [0., 0.425, -2.804], [4.43, 0.83, 0.62], 0.036);
        self.bevel(WOOD, [0., 0.882, -2.779], [4.5, 0.1, 0.69], 0.033);
        for i in -2..=2 {
            let x = i as f32 * 0.866;
            self.bevel(0x3e5270, [x, 0.474, -2.48], [0.838, 0.66, 0.05], 0.016);
            self.block(INK, [x, 0.702, -2.451], [0.21, 0.033, 0.02]);
            for j in -2..=2 {
                self.block(
                    INK,
                    [x + j as f32 * 0.056, 0.266, -2.45],
                    [0.022, 0.114, 0.015],
                );
            }
        }
        self.block(ICE, [0., 0.113, -2.485], [4.34, 0.036, 0.03]);
        for (x, c) in [(-1.123, BUILD), (1.123, SPRINT)] {
            self.bevel(FRAME, [x, 1.962, -2.849], [2.208, 1.556, 0.154], 0.041);
            self.display("wall", [x, 1.962, -2.746], 2.118, 1.437);
            self.block(c, [x, 1.962, -2.761], [2.118, 1.437, 0.025]);
            self.block(MINT, [x + 0.931, 1.211, -2.759], [0.105, 0.016, 0.024]);
        }
        for (i, c) in [MINT, ICE, BLUE, SUN].into_iter().enumerate() {
            self.block(
                c,
                [-1.95 + i as f32 * 0.167, 1.053, -2.731],
                [0.135, 0.24, 0.21],
            );
        }
        self.bevel(INK, [1.52, 1.013, -2.687], [0.975, 0.16, 0.34], 0.027);
        for i in 0..8 {
            self.block(
                ICE,
                [1.19 + i as f32 * 0.057, 1.03, -2.51],
                [0.024, 0.031, 0.023],
            );
        }
    }

    pub(super) fn dev_station(&mut self, i: usize) {
        let accents = [ICE, SUN, 0x9ba5ff, PINK];
        let edge = accents[i];
        self.bevel(0xf7bd82, [0., 0.754, 0.], [1.75, 0.104, 0.85], 0.042);
        self.bevel(FRAME, [0., 0.691, 0.], [1.66, 0.054, 0.78], 0.017);
        self.block(edge, [0., 0.702, 0.395], [1.51, 0.018, 0.023]);
        for x in [-0.675, 0.675] {
            self.bevel(STEEL, [x, 0.36, 0.], [0.1, 0.65, 0.16], 0.021);
            self.bevel(FRAME, [x, 0.062, 0.], [0.145, 0.094, 0.712], 0.024);
        }
        // Mini tower, front vents and power light.
        self.bevel(INK, [-0.517, 0.356, -0.073], [0.212, 0.57, 0.53], 0.035);
        for j in 0..6 {
            self.block(
                STEEL,
                [-0.517, 0.178 + j as f32 * 0.044, 0.197],
                [0.158, 0.02, 0.014],
            );
        }
        self.ball(edge, [-0.517, 0.563, 0.195], 0.026);
        self.bevel(STEEL, [0., 0.832, -0.234], [0.35, 0.037, 0.21], 0.011);
        self.block(INK, [0., 1.045, -0.234], [0.085, 0.414, 0.086]);
        self.bevel(FRAME, [0., 1.269, -0.217], [1.151, 0.659, 0.073], 0.03);
        for s in [-1., 1.] {
            self.block(edge, [s * 0.319, 1.238, -0.257], [0.29, 0.025, 0.018]);
        }
        self.display("desk", [0., 1.27, -0.164], 1.082, 0.586);
        self.block(EDITORS[i], [0., 1.27, -0.174], [1.082, 0.586, 0.016]);
        self.block(edge, [0., 0.96, -0.17], [0.113, 0.012, 0.02]);
        self.bevel(TEAL, [0.095, 0.817, 0.212], [1.013, 0.019, 0.36], 0.007);
        self.bevel(INK, [0., 0.849, 0.209], [0.612, 0.04, 0.214], 0.012);
        for row in 0..3 {
            for col in 0..10 {
                let c = if col == 0 { edge } else { 0x75849b };
                self.block(
                    c,
                    [(col as f32 - 4.5) * 0.056, 0.88, 0.148 + row as f32 * 0.059],
                    [0.045, 0.019, 0.048],
                );
            }
        }
        self.bevel(MILK, [0.466, 0.863, 0.227], [0.112, 0.074, 0.169], 0.033);
        self.drum(edge, [-0.689, 0.897, 0.162], 0.077, 0.181);
        self.drum(0x583a33, [-0.689, 0.989, 0.162], 0.066, 0.007);
        self.shape(
            edge,
            [-0.766, 0.896, 0.162],
            "torus(0.048,0.014,segs=12,rings=6) | rot(90,0,0)".into(),
        );
        self.shape(
            MILK,
            [0.693, 0.883, -0.215],
            "cone(0.08,0.103,0.15,segs=8)".into(),
        );
        for x in [-0.065, 0., 0.065] {
            self.ball(
                if x == 0. { MINT } else { 0x13ba78 },
                [0.693 + x, 1.04 - x.abs(), -0.215],
                0.078,
            );
        }
        self.place(0., 0.769, 0., |m| {
            m.chair();
            m.person([2, 4, 0, 1][i], true);
        });
    }
}
