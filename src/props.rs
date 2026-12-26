use super::*;
impl Model {
    pub(super) fn tree(&mut self) {
        self.shape(MILK, [0., 0.26, 0.], "cone(0.24,0.32,0.52,segs=10)".into());
        self.drum(INK, [0., 0.525, 0.], 0.28, 0.03);
        for (x, y, z, r, c) in [
            (-0.18, 1., 0.04, 0.36, 0x098667),
            (0.2, 1.16, 0.06, 0.33, 0x1aba74),
            (-0.04, 1.43, -0.1, 0.38, 0x51d46e),
        ] {
            self.rod(0x256548, [0., 0.5, 0.], [x, y, z], 0.05);
            self.ball(c, [x, y, z], r);
        }
    }
    pub(super) fn lamp(&mut self) {
        self.drum(INK, [0., 0.05, 0.], 0.24, 0.1);
        self.drum(INK, [0., 1.16, 0.], 0.04, 2.25);
        self.shape(
            0xfff0a2,
            [0., 2.28, 0.],
            "cone(0.31,0.15,0.34,segs=10)".into(),
        );
        self.drum(SUN, [0., 2.46, 0.], 0.1, 0.05);
    }
    pub(super) fn screen(&mut self) {
        let trim = self.accent;
        self.bevel(0x202c48, [0., 1.57, 0.], [4.36, 3.10, 0.18], 0.05);
        self.bevel(0x101829, [0., 1.925, 0.143], [4.29, 2.22, 0.134], 0.05);
        self.block(trim, [0., 3.076, 0.106], [4.19, 0.052, 0.04]);
        self.display("wall", [0., 1.93, 0.214], 4.13, 2.065);
        self.bevel(INK, [0., 0.38, 0.22], [4.32, 0.72, 0.58], 0.035);
        self.bevel(WOOD, [0., 0.751, 0.221], [4.36, 0.088, 0.64], 0.025);
        for i in -2..=2 {
            let x = i as f32 * 0.844;
            self.bevel(0x3b4867, [x, 0.418, 0.515], [0.808, 0.542, 0.068], 0.022);
            self.block(0xbbc5d6, [x, 0.59, 0.56], [0.19, 0.028, 0.028]);
            for k in -2..=2 {
                self.block(
                    STEEL,
                    [x + k as f32 * 0.116, 1.5, -0.098],
                    [0.05, 2.58, 0.02],
                );
            }
        }
        self.block(trim, [0., 0.106, 0.523], [4.14, 0.033, 0.035]);
    }
    pub(super) fn chair(&mut self) {
        for i in 0..5 {
            self.place(0., 0., i as f32 * 0.8, |m| {
                m.rod(INK, [0., 0.14, 0.], [0.31, 0.09, 0.], 0.036);
                m.ball(STEEL, [0.31, 0.067, 0.], 0.057);
            });
        }
        self.block(self.accent, [0., 1.03, 0.343], [0.4, 0.04, 0.028]);
        self.drum(STEEL, [0., 0.24, 0.], 0.058, 0.32);
        self.bevel(INK, [0., 0.43, 0.], [0.63, 0.14, 0.61], 0.05);
        self.bevel(STEEL, [0., 0.77, 0.27], [0.63, 0.67, 0.13], 0.05);
        self.block(INK, [0., 0.82, 0.34], [0.12, 0.56, 0.05]);
    }
    pub(super) fn person(&mut self, n: usize, sitting: bool) {
        let shirt = [0x5087fa, 0xff6653, 0xffbc22, 0x1dbeab, 0xaa70fb, MILK][n % 6];
        let hair = [0x392239, 0xa64020, 0x20172e, 0xffb435, 0x512638][n % 5];
        let skin = [0xffba87, 0xffceac, 0xb86a43][n % 3];
        let y = if sitting { 0.5 } else { 0.79 };
        for s in [-1., 1.] {
            let x = s * 0.127;
            let z = if sitting { -0.33 } else { 0. };
            self.bevel(INK, [x, y / 2., z], [0.2, y, 0.21], 0.036);
            self.bevel(MILK, [x, 0.1, z - 0.055], [0.21, 0.17, 0.34], 0.04);
            if sitting {
                self.block(INK, [x, y + 0.05, -0.16], [0.2, 0.16, 0.41]);
            }
            let wrist = [
                0.29 * s,
                y + if sitting { 0.32 } else { 0.01 },
                if sitting { -0.43 } else { -0.08 },
            ];
            self.rod(shirt, [0.23 * s, y + 0.43, 0.], wrist, 0.094);
            self.ball(skin, wrist, 0.105);
        }
        self.bevel(shirt, [0., y + 0.31, 0.], [0.5, 0.57, 0.35], 0.08);
        self.bevel(skin, [0., y + 0.85, -0.03], [0.52, 0.52, 0.49], 0.085);
        self.bevel(hair, [0., y + 1.05, -0.02], [0.57, 0.25, 0.55], 0.08);
        self.bevel(hair, [0., y + 0.9, 0.14], [0.56, 0.36, 0.25], 0.055);
        for s in [-1., 1.] {
            self.block(INK, [s * 0.115, y + 0.84, -0.28], [0.045, 0.076, 0.025]);
            self.ball(skin, [s * 0.25, y + 0.79, 0.], 0.062);
        }
        if n % 3 == 0 {
            self.ball(hair, [0., y + 1.19, 0.1], 0.165);
        }
        if n % 3 == 2 {
            self.block(INK, [0., y + 1.18, 0.], [0.62, 0.075, 0.11]);
            for s in [-1., 1.] {
                self.block(INK, [s * 0.305, y + 1., 0.], [0.052, 0.39, 0.11]);
                self.bevel(SUN, [s * 0.32, y + 0.84, 0.], [0.14, 0.24, 0.22], 0.05);
            }
        }
    }
    pub(super) fn desk(&mut self, n: usize) {
        self.bevel(WOOD, [0., 0.755, 0.], [1.78, 0.11, 0.86], 0.04);
        for x in [-0.73, 0.73] {
            self.block(INK, [x, 0.36, 0.], [0.075, 0.72, 0.69]);
            self.block(STEEL, [x, 0.34, 0.], [0.08, 0.43, 0.45]);
        }
        self.block(STEEL, [0., 0.835, -0.18], [0.43, 0.05, 0.24]);
        self.block(INK, [0., 1., -0.18], [0.09, 0.3, 0.085]);
        self.bevel(INK, [0., 1.235, -0.18], [1.03, 0.59, 0.08], 0.03);
        self.block(0x203654, [0., 1.235, -0.135], [0.94, 0.5, 0.02]);
        self.display("desk", [0., 1.235, -0.122], 0.94, 0.5);
        let edge = [ICE, SUN, MINT, PINK][n % 4];
        self.block(edge, [0., 0.746, 0.43], [1.63, 0.026, 0.018]);
        self.block(STEEL, [0., 1.247, -0.224], [0.56, 0.022, 0.017]);
        self.block(edge, [0., 1.28, -0.224], [0.216, 0.024, 0.017]);
        self.bevel(INK, [0.091, 0.817, 0.215], [1.01, 0.014, 0.36], 0.004);
        self.bevel(STEEL, [0., 0.844, 0.221], [0.592, 0.041, 0.201], 0.012);
        for i in 0..3 {
            for j in 0..9 {
                self.block(
                    if j == 0 { edge } else { 0xb6c4df },
                    [(j as f32 - 4.) * 0.061, 0.872, 0.162 + i as f32 * 0.058],
                    [0.05, 0.016, 0.046],
                );
            }
        }
        self.shape(
            MILK,
            [-0.753, 0.908, 0.08],
            "torus(0.048,0.015,segs=12,rings=6) | rot(90,0,0)".into(),
        );
        self.bevel(MILK, [0.46, 0.85, 0.23], [0.113, 0.075, 0.16], 0.03);
        self.drum(MILK, [-0.67, 0.91, 0.08], 0.084, 0.2);
        self.drum(0x682f26, [-0.67, 1.01, 0.08], 0.062, 0.01);
        self.place(0., 0.77, 0., |m| {
            m.chair();
            m.person(n, true)
        });
    }
    pub(super) fn server(&mut self) {
        self.bevel(INK, [0., 1.15, 0.], [0.87, 2.3, 0.8], 0.05);
        for i in 0..10 {
            let y = 0.2 + i as f32 * 0.21;
            self.block(STEEL, [0., y, 0.408], [0.74, 0.146, 0.035]);
            self.block(INK, [-0.07, y, 0.43], [0.53, 0.1, 0.02]);
            self.block(
                if i % 3 == 0 { ICE } else { MINT },
                [-0.12, y, 0.445],
                [0.32, 0.031, 0.015],
            );
            self.block(SUN, [0.276, y, 0.437], [0.06, 0.06, 0.023]);
        }
    }
    pub(super) fn shelf(&mut self) {
        self.block(INK, [0., 1., -0.21], [1.6, 2., 0.08]);
        for x in [-0.77, 0.77] {
            self.block(WOOD, [x, 1., 0.], [0.08, 2., 0.54]);
        }
        for row in 0..5 {
            let h = row as f32 * 0.48 + 0.06;
            self.block(MILK, [0., h, 0.], [1.54, 0.08, 0.54]);
            if row < 4 {
                for col in 0..8 {
                    let a = col + row * 3;
                    let bh = 0.28 + 0.035 * (a % 4) as f32;
                    self.block(
                        [MILK, BLUE, PINK, ICE, SUN, STEEL, MINT][a % 7],
                        [-0.63 + col as f32 * 0.18, h + 0.04 + bh * 0.5, 0.02],
                        [0.16, bh, 0.33],
                    );
                }
            }
        }
    }
    pub(super) fn sofa(&mut self) {
        self.bevel(INK, [0., 0.22, 0.], [2.65, 0.35, 0.9], 0.07);
        self.bevel(0xe95954, [0., 0.69, -0.38], [2.7, 0.93, 0.29], 0.09);
        for x in [-0.83, 0., 0.83] {
            self.bevel(0xff7860, [x, 0.47, 0.12], [0.816, 0.25, 0.8], 0.08);
            self.bevel(0xff8867, [x, 0.84, -0.207], [0.82, 0.56, 0.24], 0.075);
        }
        for x in [-1.3, 1.3] {
            self.bevel(PINK, [x, 0.59, 0.], [0.27, 0.55, 1.], 0.075);
        }
    }
}

impl Model {
    pub(super) fn safe(&mut self) {
        self.bevel(STEEL, [0., 0.86, 0.], [1.54, 1.72, 1.1], 0.1);
        self.bevel(INK, [0., 0.85, 0.56], [1.36, 1.49, 0.12], 0.04);
        self.bevel(0x8496b4, [0., 0.85, 0.63], [1.23, 1.36, 0.1], 0.04);
        self.shape(INK, [0., 0.88, 0.695], "cyl(0.38,0.06,axis=y)".into());
        self.shape(
            SUN,
            [0., 0.88, 0.74],
            "torus(0.27,0.04) | rot(90,0,0)".into(),
        );
        for a in 0..3 {
            let (s, c) = (a as f32 * TAU / 3.).sin_cos();
            self.rod(
                SUN,
                [0., 0.88, 0.77],
                [c * 0.29, 0.88 + s * 0.29, 0.77],
                0.032,
            );
        }
        for i in 0..4 {
            self.drum(SUN, [-0.29, 1.75 + i as f32 * 0.063, 0.], 0.225, 0.052);
        }
    }
    pub(super) fn parcel(&mut self, y: f32) {
        self.bevel(0xcb864a, [0., y + 0.322, 0.], [0.86, 0.64, 0.78], 0.021);
        self.block(WOOD, [0., y + 0.333, 0.], [0.149, 0.65, 0.79]);
        self.block(MILK, [0.224, y + 0.39, 0.399], [0.223, 0.163, 0.012]);
        for i in 0..5 {
            self.block(
                INK,
                [0.15 + i as f32 * 0.036, y + 0.4, 0.41],
                [0.016, 0.083, 0.012],
            );
        }
    }
    pub(super) fn radar(&mut self) {
        self.drum(INK, [0., 0.435, 0.], 0.85, 0.87);
        self.drum(STEEL, [0., 0.89, 0.], 1.34, 0.19);
        self.drum(0x113347, [0., 1., 0.], 1.25, 0.04);
        for r in [0.38, 0.8, 1.19] {
            self.shape(
                MINT,
                [0., 1.036, 0.],
                format!("torus({r},0.018,segs=36,rings=6)"),
            );
        }
        for turn in 0..2 {
            self.place(0., 0., turn as f32, |m| {
                m.block(0x319082, [0., 1.03, 0.], [2.43, 0.023, 0.024])
            });
        }
        self.rod(MINT, [0., 1.055, 0.], [0.78, 1.055, 0.94], 0.043);
        for (x, z) in [(0.5, 0.4), (-0.39, 0.86), (-0.56, -0.48)] {
            self.ball(SUN, [x, 1.096, z], 0.085);
        }
    }
    pub(super) fn board(&mut self) {
        for x in [-1., 1.] {
            self.block(INK, [x, 0.42, 0.], [0.074, 0.84, 0.074]);
            self.block(INK, [x, 0.055, 0.], [0.25, 0.106, 0.54]);
        }
        self.bevel(STEEL, [0., 1.34, 0.], [2.58, 1.55, 0.125], 0.041);
        self.block(MILK, [0., 1.34, 0.07], [2.45, 1.39, 0.04]);
        for (i, c) in [PINK, SUN, MINT].into_iter().enumerate() {
            let x = i as f32 * 0.789 - 0.789;
            self.block(c, [x, 1.87, 0.113], [0.65, 0.105, 0.041]);
            for j in 0..(i + 2) {
                self.block(
                    c,
                    [
                        x - 0.15 + 0.31 * (j % 2) as f32,
                        1.5 - 0.43 * (j / 2) as f32,
                        0.118,
                    ],
                    [0.26, 0.299, 0.044],
                );
            }
        }
    }
    pub(super) fn beacon(&mut self) {
        self.drum(INK, [0., 0.08, 0.], 0.45, 0.16);
        self.drum(STEEL, [0., 0.85, 0.], 0.088, 1.6);
        for (i, c) in [MINT, SUN, 0xff293a].into_iter().enumerate() {
            let y = 1.69 + i as f32 * 0.29;
            self.drum(INK, [0., y, 0.], 0.278, 0.073);
            self.drum(c, [0., y + 0.14, 0.], 0.249, 0.217);
        }
        self.drum(INK, [0., 2.56, 0.], 0.28, 0.071);
    }
}
