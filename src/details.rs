use super::*;

const OAK: u32 = 0x984f35;
const NAVY: u32 = 0x22355a;
const BRASS: u32 = 0xffc958;

impl Model {
    pub(super) fn rug(&mut self, w: f32, d: f32, color: u32) {
        self.bevel(color, [0., 0.018, 0.], [w, 0.018, d], 0.006);
        for s in [-1., 1.] {
            self.block(
                self.accent,
                [s * (w / 2. - 0.085), 0.029, 0.],
                [0.026, 0.004, d - 0.15],
            );
            self.block(
                self.accent,
                [0., 0.029, s * (d / 2. - 0.085)],
                [w - 0.15, 0.004, 0.026],
            );
        }
    }

    pub(super) fn planks(&mut self, w: f32, d: f32) {
        let n = (d / 0.32) as i32;
        let width = (d - 0.42) / n as f32;
        for i in 0..n {
            let z = (i as f32 + 0.5 - n as f32 / 2.) * width;
            let join = (i % 4) as f32 - 1.5;
            for side in [-1., 1.] {
                let end = side * (w - 0.42) * 0.5;
                let paint = [0x99553c, 0xa55d43, 0xb36a48, 0xb96749, 0xa75a3b]
                    [((i * 3 + side as i32 + 1) % 5) as usize];
                self.block(
                    paint,
                    [(end + join) * 0.5, 0.009, z],
                    [(end - join).abs() - 0.009, 0.003, width - 0.009],
                );
            }
        }
    }

    fn bench(&mut self, w: f32, d: f32) {
        self.bevel(NAVY, [0., 0.43, 0.], [w - 0.13, 0.84, d - 0.11], 0.04);
        self.bevel(WOOD, [0., 0.879, 0.], [w, 0.085, d], 0.026);
        self.block(INK, [0., 0.45, d / 2. - 0.041], [w - 0.28, 0.55, 0.04]);
        self.block(
            self.accent,
            [0., 0.75, d / 2. - 0.039],
            [w - 0.28, 0.03, 0.03],
        );
        for i in -3..=3 {
            self.block(
                STEEL,
                [i as f32 * 0.066, 0.424, d / 2. - 0.014],
                [0.027, 0.25, 0.02],
            );
        }
    }

    fn device(&mut self, c: u32) {
        self.bevel(INK, [0., 0.27, 0.], [0.256, 0.504, 0.072], 0.031);
        self.block(MILK, [0., 0.275, 0.04], [0.218, 0.43, 0.014]);
        self.block(c, [0., 0.371, 0.054], [0.19, 0.151, 0.018]);
        for j in 0..3 {
            self.block(
                STEEL,
                [0., 0.236 - j as f32 * 0.05, 0.054],
                [0.15, 0.02, 0.012],
            );
        }
        self.bevel(STEEL, [0., 0.038, 0.], [0.32, 0.075, 0.256], 0.023);
    }

    pub(super) fn device_lab(&mut self) {
        self.bench(2., 0.84);
        self.raised(0.922, |m| {
            for (i, c) in [MINT, BLUE, PINK, SUN].into_iter().enumerate() {
                m.place(-0.664 + i as f32 * 0.445, 0., 0., |m| m.device(c));
            }
        });
        for x in [-0.9, 0.9] {
            self.rod(STEEL, [x, 0.93, -0.28], [x, 1.77, -0.28], 0.03);
        }
        self.bevel(INK, [0., 1.77, -0.27], [1.92, 0.117, 0.223], 0.028);
        self.block(ICE, [0., 1.73, -0.148], [1.81, 0.044, 0.04]);
    }

    pub(super) fn prototype(&mut self) {
        self.drum(INK, [0., 0.087, 0.], 0.65, 0.16);
        self.drum(MINT, [0., 0.188, 0.], 0.57, 0.06);
        self.bevel(INK, [0., 1.28, 0.], [1.15, 2.2, 0.214], 0.097);
        self.display("app", [0., 1.28, 0.111], 1.006, 1.985);
        self.block(MINT, [1.15 / 2., 1.67, 0.], [0.052, 0.29, 0.082]);
    }

    pub(super) fn printer(&mut self) {
        self.bench(1.34, 0.88);
        self.bevel(MILK, [0., 1.185, 0.], [1.131, 0.52, 0.732], 0.068);
        self.bevel(INK, [0., 1.452, 0.], [1.084, 0.082, 0.709], 0.039);
        self.block(STEEL, [0., 1.148, 0.375], [0.878, 0.18, 0.042]);
        self.block(MILK, [0., 1.136, 0.484], [0.554, 0.022, 0.245]);
        self.block(MINT, [0.361, 1.336, 0.365], [0.158, 0.052, 0.021]);
        for j in 0..3 {
            self.block(
                STEEL,
                [0., 1.149, 0.464 + j as f32 * 0.044],
                [0.36, 0.007, 0.014],
            );
        }
        self.block(MILK, [0., 1.5, 0.], [0.67, 0.018, 0.522]);
    }

    pub(super) fn conveyor(&mut self) {
        for x in [-1.57, 1.57] {
            for z in [-0.44, 0.44] {
                self.block(INK, [x, 0.286, z], [0.108, 0.56, 0.103]);
            }
        }
        for side in [-1., 1.] {
            self.bevel(STEEL, [0., 0.552, side * 0.532], [3.77, 0.2, 0.099], 0.024);
            self.block(SUN, [0., 0.592, side * 0.585], [3.66, 0.043, 0.018]);
            self.block(NAVY, [0.18, 1.106, side * 0.526], [0.188, 1.172, 0.141]);
            self.block(ICE, [0.18, 1.465, side * 0.606], [0.088, 0.241, 0.022]);
        }
        self.bevel(INK, [0.18, 1.77, 0.], [0.26, 0.175, 1.21], 0.036);
        self.block(MINT, [0.18, 1.673, 0.], [0.2, 0.035, 0.92]);
        for i in -10..=10 {
            self.shape(
                0x9ca8bc,
                [i as f32 * 0.175, 0.585, 0.],
                "cyl(0.077,1,axis=y,segs=12)".into(),
            );
        }
        for x in [-1.22, 0.18, 1.28] {
            self.place(x, 0., 0., |m| m.parcel(0.662));
        }
    }

    pub(super) fn terminal(&mut self) {
        self.bench(2.62, 0.91);
        for x in [-0.74, 0.74] {
            self.bevel(INK, [x, 1.217, -0.19], [0.956, 0.61, 0.084], 0.038);
            self.display("desk", [x, 1.217, -0.144], 0.862, 0.508);
            for j in 0..5 {
                self.block(
                    [MINT, SUN, PINK, ICE, STEEL][j],
                    [x - 0.33 + j as f32 * 0.165, 0.946, 0.232],
                    [0.115, 0.051, 0.127],
                );
            }
        }
    }

    pub(super) fn reception(&mut self) {
        self.bevel(MILK, [0., 0.52, 0.], [4.3, 1.04, 0.74], 0.06);
        self.block(WOOD, [0., 1.066, 0.], [4.38, 0.092, 0.8]);
        self.bevel(NAVY, [0., 0.538, 0.379], [4.13, 0.814, 0.062], 0.025);
        for i in -8..=8 {
            self.block(
                if i % 2 == 0 { BRASS } else { WOOD },
                [i as f32 * 0.219, 0.553, 0.42],
                [0.073, 0.65, 0.042],
            );
        }
        for x in [-1.48, -0.234, 1.015] {
            self.place(x, 0., 0., |m| m.raised(1.112, |m| m.device(BLUE)));
        }
        self.drum(INK, [1.764, 1.153, 0.], 0.151, 0.077);
        self.ball(BRASS, [1.764, 1.222, 0.], 0.128);
        self.drum(BRASS, [1.764, 1.357, 0.], 0.041, 0.054);
    }

    pub(super) fn network(&mut self) {
        self.drum(NAVY, [0., 0.127, 0.], 1.174, 0.24);
        self.drum(ICE, [0., 0.257, 0.], 1.096, 0.044);
        self.drum(INK, [0., 0.302, 0.], 1.025, 0.06);
        self.ball(ICE, [0., 1.401, 0.], 0.342);
        for i in 0..9 {
            let (s, c) = (i as f32 * TAU / 9.).sin_cos();
            let p = [0.89 * c, 1.442 + 0.667 * (2. * s * c), 0.89 * s];
            self.rod(ICE, [0., 1.401, 0.], p, 0.027);
            self.rod(STEEL, [p[0], 0.289, p[2]], p, 0.018);
            self.ball([MINT, 0xc08fff, SUN][i % 3], p, 0.156);
            self.drum(MINT, [p[0], 0.339, p[2]], 0.077, 0.032);
        }
        self.shape(
            ICE,
            [0., 1.44, 0.],
            "torus(1.23,0.022,segs=48,rings=6) | rot(48,0,0)".into(),
        );
    }

    pub(super) fn books(&mut self) {
        for j in 0..3 {
            self.place(0., 0., j as f32 * 0.091, |m| {
                let y = 0.057 + j as f32 * 0.114;
                m.bevel(
                    [PINK, BLUE, SUN][j],
                    [0., y, 0.],
                    [0.453, 0.109, 0.32],
                    0.018,
                );
                m.block(MILK, [0.018, y, 0.021], [0.429, 0.062, 0.299]);
            });
        }
    }

    pub(super) fn award(&mut self) {
        self.bevel(INK, [0., 0.464, 0.], [0.733, 0.92, 0.753], 0.04);
        self.block(BRASS, [0., 0.615, 0.383], [0.469, 0.196, 0.032]);
        self.drum(BRASS, [0., 0.981, 0.], 0.236, 0.123);
        self.drum(BRASS, [0., 1.202, 0.], 0.078, 0.465);
        self.shape(
            BRASS,
            [0., 1.539, 0.],
            "cone(0.104,0.342,0.482,segs=16)".into(),
        );
        for x in [-0.312, 0.312] {
            self.shape(
                BRASS,
                [x, 1.551, 0.],
                "torus(0.159,0.032,segs=18,rings=6) | rot(90,0,0)".into(),
            );
        }
    }

    pub(super) fn coffee_bar(&mut self) {
        self.bevel(OAK, [0., 1.754, -0.516], [4.93, 2.813, 0.138], 0.035);
        for i in -11..=11 {
            self.block(
                0xc78247,
                [i as f32 * 0.206, 1.987, -0.429],
                [0.064, 2.272, 0.038],
            );
        }
        for j in 0..2 {
            let y = 2.197 + j as f32 * 0.482;
            self.bevel(INK, [0., y, -0.222], [4.81, 0.07, 0.481], 0.021);
            self.block(BRASS, [0., y - 0.048, -0.048], [4.723, 0.032, 0.046]);
            for i in 0..11 {
                let x = (i as f32 - 5.) * 0.39;
                let c = [MINT, PINK, MILK, ICE, BRASS][(i + j) % 5];
                self.drum(c, [x, y + 0.181, -0.214], 0.111, 0.296);
                self.drum(INK, [x, y + 0.338, -0.214], 0.116, 0.042);
                self.block(MILK, [x, y + 0.192, -0.105], [0.121, 0.081, 0.022]);
            }
        }
        self.bevel(INK, [0., 1.583, -0.064], [1.32, 0.81, 0.664], 0.071);
        self.block(STEEL, [0., 1.53, 0.256], [1.141, 0.535, 0.041]);
        self.block(MILK, [0., 1.864, 0.311], [1.255, 0.198, 0.167]);
        for x in [-0.333, 0.333] {
            self.drum(INK, [x, 1.733, 0.345], 0.107, 0.104);
            self.drum(MILK, [x, 1.356, 0.349], 0.118, 0.192);
            self.drum(OAK, [x, 1.455, 0.349], 0.091, 0.012);
            self.ball(MINT, [x, 1.889, 0.404], 0.045);
        }
        self.block(INK, [0., 1.226, 0.348], [1.29, 0.094, 0.315]);
    }

    pub(super) fn laptop(&mut self) {
        self.bevel(STEEL, [0., 0.881, 0.], [0.677, 0.04, 0.376], 0.018);
        self.block(INK, [0., 0.909, 0.], [0.532, 0.022, 0.168]);
        self.bevel(INK, [0., 1.064, -0.178], [0.671, 0.41, 0.052], 0.022);
        self.block(ICE, [0., 1.07, -0.208], [0.12, 0.072, 0.016]);
        self.display("desk", [0., 1.064, -0.148], 0.613, 0.347);
    }
}
