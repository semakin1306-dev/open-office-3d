use super::*;

const GRAPHITE: u32 = 0x17142e;
const LILAC: u32 = 0xd6acff;
const CORAL: u32 = 0xff4b87;
const GLOW: u32 = 0xffefcf;

impl Model {
    pub(super) fn social(&mut self) {
        // Editing suites on the right, a photo set on the left.
        self.bevel(0x563079, [1.78, 0.023, 0.34], [2.65, 0.025, 5.08], 0.006);
        for x in [0.514, 3.04] {
            self.block(LILAC, [x, 0.04, 0.34], [0.024, 0.012, 4.84]);
        }
        for (i, z) in [-1.12, 1.18].into_iter().enumerate() {
            self.place(1.7, z, 0., |m| {
                m.desk(i + 2);
                m.block(INK, [0.71, 1., -0.178], [0.228, 0.376, 0.212]);
                for y in [0.928, 1.094] {
                    m.shape(
                        LILAC,
                        [0.71, y, -0.066],
                        "cyl(0.062,0.024,axis=y,segs=12)".into(),
                    );
                    m.shape(
                        INK,
                        [0.71, y, -0.044],
                        "cyl(0.038,0.024,axis=y,segs=12)".into(),
                    );
                }
                // Jog wheel and transport controls for the editor.
                m.bevel(GRAPHITE, [0.686, 0.84, 0.214], [0.299, 0.056, 0.278], 0.015);
                m.drum(STEEL, [0.713, 0.888, 0.21], 0.086, 0.04);
                for k in 0..3 {
                    m.block(
                        [MINT, CORAL, LILAC][k],
                        [0.588, 0.876, 0.15 + k as f32 * 0.072],
                        [0.044, 0.02, 0.045],
                    );
                }
            });
        }
        self.bevel(GRAPHITE, [0., 1.53, -3.47], [5.39, 3., 0.21], 0.06);
        self.block(CORAL, [0., 2.99, -3.34], [5.21, 0.048, 0.045]);
        self.bevel(0x352449, [0., 0.476, -3.17], [5.36, 0.91, 0.7], 0.047);
        self.block(WOOD, [0., 0.952, -3.17], [5.4, 0.09, 0.75]);
        for i in -3..=3 {
            let x = i as f32 * 0.746;
            self.bevel(0x57426c, [x, 0.49, -2.8], [0.71, 0.736, 0.06], 0.025);
            self.block(LILAC, [x, 0.721, -2.76], [0.21, 0.034, 0.025]);
        }
        self.display("wall", [0., 1.982, -3.288], 5.15, 1.81);
        self.block(0x271f40, [0., 1.982, -3.326], [5.15, 1.81, 0.071]);
        for i in 0..3 {
            self.block(
                [ICE, BLUE, CORAL][i],
                [(i as f32 - 1.) * 1.72, 0.085, -2.787],
                [1.61, 0.043, 0.028],
            );
        }
        self.place(-2.14, 0.21, 0., |m| {
            m.drum(0x622976, [0., 0.075, 0.], 1.27, 0.14);
            m.drum(LILAC, [0., 0.15, 0.], 1.19, 0.042);
            m.drum(0xfaa1d1, [0., 0.19, 0.], 1.11, 0.042);
            m.raised(0.211, |m| m.place(0., -0.13, 2., |m| m.person(1, false)));
            // Backdrop and illuminated rails.
            m.bevel(0x542a85, [0., 1.38, -1.34], [2.52, 2.73, 0.14], 0.052);
            m.block(0x863cb4, [0., 1.42, -1.257], [2.29, 2.42, 0.022]);
            for s in [-1., 1.] {
                m.block(GLOW, [s * 1.14, 1.46, -1.224], [0.046, 2.45, 0.046]);
                m.block(CORAL, [s * 1.01, 1.52, -1.224], [0.06, 2.33, 0.038]);
            }
            m.shape(
                GLOW,
                [0., 1.64, -1.214],
                "torus(0.826,0.045,segs=36,rings=6) | rot(90,0,0)".into(),
            );
            m.rod(INK, [0.52, 0.15, 0.36], [0.52, 1.56, 0.36], 0.029);
            m.rod(INK, [0.52, 1.56, 0.36], [0.196, 1.71, 0.25], 0.035);
            m.rod(STEEL, [0.256, 1.68, 0.27], [0.156, 1.73, 0.235], 0.083);
            m.drum(INK, [0.52, 0.22, 0.36], 0.13, 0.052);
        });
        self.bevel(GRAPHITE, [-2.14, 2.88, -1.13], [1.24, 0.32, 0.12], 0.04);
        self.display("tally", [-2.14, 2.88, -1.066], 1.17, 0.26);
        // Recording camera facing the presenter, with a flip-out viewfinder.
        self.place(-2.14, 2.68, 0., |m| {
            m.tripod(1.31);
            m.bevel(GRAPHITE, [0., 1.55, 0.], [0.66, 0.47, 0.44], 0.055);
            m.bevel(STEEL, [0.14, 1.79, 0.], [0.31, 0.146, 0.35], 0.031);
            for (z, r, c) in [
                (-0.29, 0.214, INK),
                (-0.389, 0.189, STEEL),
                (-0.46, 0.202, INK),
                (-0.524, 0.134, BLUE),
            ] {
                m.shape(c, [0., 1.56, z], format!("cyl({r},0.109,axis=y,segs=16)"));
            }
            m.block(INK, [-0.514, 1.56, 0.183], [0.41, 0.295, 0.052]);
            m.block(CORAL, [-0.514, 1.56, 0.215], [0.357, 0.242, 0.025]);
            m.ball(PINK, [0.207, 1.65, 0.224], 0.038);
            m.block(STEEL, [0., 1.52, 0.231], [0.254, 0.099, 0.034]);
        });
        self.place(-0.31, 1.56, 0.32, |m| {
            m.tripod(1.36);
            m.shape(
                INK,
                [0., 1.89, 0.],
                "torus(0.5,0.086,segs=32,rings=8) | rot(90,0,0)".into(),
            );
            for z in [-0.058, 0.058] {
                m.shape(
                    GLOW,
                    [0., 1.89, z],
                    "torus(0.5,0.056,segs=32,rings=8) | rot(90,0,0)".into(),
                );
            }
            m.block(INK, [0., 1.676, 0.], [0.043, 0.55, 0.047]);
            m.bevel(STEEL, [0., 1.926, 0.], [0.21, 0.387, 0.059], 0.018);
            m.block(ICE, [0., 1.926, 0.031], [0.175, 0.32, 0.018]);
        });
        self.place(-3.36, 1.62, -0.51, |m| {
            m.tripod(1.93);
            m.shape(
                INK,
                [0., 2.19, 0.],
                "cone(0.48,0.22,0.33,segs=8) | rot(-90,0,0)".into(),
            );
            m.shape(
                GLOW,
                [0., 2.19, -0.17],
                "cyl(0.44,0.03,segs=8,axis=y)".into(),
            );
        });
    }
    fn tripod(&mut self, h: f32) {
        self.drum(INK, [0., h - 0.39, 0.], 0.043, 0.81);
        self.drum(STEEL, [0., h - 0.65, 0.], 0.091, 0.134);
        for i in 0..3 {
            self.place(0., 0., i as f32 * 4. / 3., |m| {
                m.rod(INK, [0., h - 0.7, 0.], [0.42, 0.052, 0.], 0.037);
                m.drum(STEEL, [0.42, 0.045, 0.], 0.054, 0.078);
            });
        }
    }
}
