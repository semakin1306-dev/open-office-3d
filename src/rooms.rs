use super::*;
impl Room {
    pub(super) fn build(&self) -> Model {
        let mut m = Model::new(self.color);
        let (w, d) = (self.w, self.d);
        let (l, b) = (-w / 2., -d / 2.);
        m.bevel(0xe4efff, [0., -0.081, 0.], [w, 0.155, d], 0.05);
        m.bevel(
            self.color,
            [0., -0.025, 0.],
            [w - 0.14, 0.065, d - 0.14],
            0.022,
        );
        if matches!(self.id, "director" | "knowledge" | "lounge") {
            m.planks(w, d);
        }
        // Low open partitions, with a planter running along the back.
        m.block(INK, [0., 0.21, b + 0.2], [w - 0.16, 0.44, 0.28]);
        m.block(MILK, [0., 0.455, b + 0.2], [w - 0.16, 0.072, 0.33]);
        m.block(INK, [l + 0.18, 0.2, b + 1.6], [0.26, 0.4, 3.]);
        m.block(MILK, [l + 0.18, 0.42, b + 1.6], [0.3, 0.08, 3.]);
        for side in [-1., 1.] {
            for i in 0..4 {
                m.ball(
                    [0x0eb582, 0x55d579][i % 2],
                    [side * (w * 0.5 - 0.38 - i as f32 * 0.35), 0.575, b + 0.2],
                    0.19,
                );
            }
        }
        if self.id != "events" {
            m.place(l + 0.74, b + 0.89, 0., Model::tree);
        }
        m.place(
            -l - 0.5,
            b + if self.id == "events" { 1.37 } else { 0.64 },
            0.,
            Model::lamp,
        );
        // Keep the front corners low where equipment would otherwise be hidden.
        if matches!(
            self.id,
            "product" | "qa" | "library" | "hq" | "radar" | "events" | "finance" | "support"
        ) {
            m.place(-l - 0.607, -b - 0.491, 0., |m| {
                m.bevel(INK, [0., 0.183, 0.], [0.84, 0.36, 0.431], 0.044);
                m.block(MILK, [0., 0.363, 0.], [0.86, 0.043, 0.452]);
                for i in -1..=1 {
                    m.ball(
                        if i == 0 { 0x1aba74 } else { 0x51d46e },
                        [i as f32 * 0.244, 0.477, 0.],
                        0.19,
                    );
                }
            });
        } else {
            m.place(-l - 0.76, -b - 0.79, 0., Model::tree);
        }
        match self.id {
            "clients" => {
                m.place(0.85, -2.96, 0., Model::screen);
                m.place(-3.63, 0.21, 1., Model::screen);
                m.place(1.32, -0.78, 0., |m| m.rug(4.46, 2.77, NAVY));
                for (i, x) in [0.26, 2.38].into_iter().enumerate() {
                    m.place(x, -1.15, 0., |m| m.desk(i + 1));
                }
                // Linked account markers on a circular inlay by the consultation table.
                m.place(-1.72, 0.86, 0., |m| {
                    m.drum(INK, [0., 0.105, 0.], 1.22, 0.2);
                    m.drum(MINT, [0., 0.22, 0.], 1.17, 0.038);
                    m.drum(NAVY, [0., 0.25, 0.], 1.11, 0.048);
                    for (x, z, h, c) in [
                        (0., -0.54, 1.14, ICE),
                        (-0.57, 0.38, 0.66, SUN),
                        (0.57, 0.38, 0.84, MINT),
                    ] {
                        m.rod(MILK, [0., 0.29, 0.], [x, 0.29, z], 0.034);
                        m.drum(c, [x, 0.30, z], 0.36, 0.055);
                        m.drum(STEEL, [x, (0.32 + h) / 2., z], 0.29, h - 0.32);
                        m.bevel(c, [x, h + 0.125, z], [0.59, 0.27, 0.36], 0.1);
                        m.ball(c, [x, h + 0.47, z], 0.198);
                    }
                });
                m.place(1.08, 1.98, 0., |m| {
                    m.drum(NAVY, [0., 0.032, 0.], 1.31, 0.037);
                    m.drum(INK, [0., 0.1, 0.], 0.35, 0.09);
                    m.drum(STEEL, [0., 0.42, 0.], 0.1, 0.61);
                    m.drum(WOOD, [0., 0.76, 0.], 0.65, 0.092);
                    m.place(0., 0., 0.25, |m| m.raised(0.81, Model::books));
                    for side in [-1., 1.] {
                        m.place(side * 1.03, 0., side, Model::chair);
                    }
                });
            }
            "dev" => {
                m.development();
                m.place(-2.78, 2.13, 0., |m| {
                    m.drum(INK, [0., 0.38, 0.], 0.375, 0.74);
                    m.drum(MINT, [0., 0.77, 0.], 0.35, 0.048);
                    m.shape(
                        ICE,
                        [0., 1.24, 0.],
                        "torus(0.337,0.068,segs=24,rings=6) | rot(90,0,0)".into(),
                    );
                    for (a, b) in [
                        ([-0.16, 1.24, 0.], [0., 1.09, 0.]),
                        ([0., 1.09, 0.], [0.2, 1.38, 0.]),
                    ] {
                        m.rod(MINT, a, b, 0.036);
                    }
                });
            }
            "engineering" => {
                m.place(0., -3.46, 0., Model::screen);
                m.place(0., 0.32, 0., |m| m.rug(5.55, 5.67, 0x26366c));
                for (i, (x, z)) in [(-1.28, -1.34), (1.28, -1.34), (-1.28, 1.04), (1.28, 1.04)]
                    .into_iter()
                    .enumerate()
                {
                    m.place(x, z, 0., |m| m.dev_station(i));
                }
                for s in [-1., 1.] {
                    m.place(s * 3.06, -1.92, -s * 0.23, Model::server);
                    for i in -3..=3 {
                        m.block(
                            ICE,
                            [s * 2.99, 0.023, 0.43 + i as f32 * 0.62],
                            [0.065, 0.018, 0.361],
                        );
                    }
                }
            }
            "social" => m.social(),
            "events" => m.hub(),
            "lounge" => m.lounge(),
            "meeting" => m.meeting(),
            "director" => {
                m.place(0., -3.39, 0., Model::screen);
                m.place(-3.29, -0.8, 1., Model::shelf);
                m.place(0., -0.6, 2., |m| m.desk(0));
                m.place(0., -0.6, 0., |m| {
                    m.bevel(0x5d3241, [0., 0.414, 0.313], [1.68, 0.692, 0.137], 0.039);
                    m.block(SUN, [0., 0.613, 0.392], [1.56, 0.032, 0.029]);
                    for x in [-1.17, 1.17] {
                        m.bevel(0x5d3241, [x, 0.389, 0.], [0.535, 0.761, 0.748], 0.041);
                        m.bevel(WOOD, [x, 0.758, 0.], [0.558, 0.104, 0.841], 0.024);
                        m.place(x, 0., 0., |m| m.raised(0.812, Model::books));
                    }
                });
                m.place(-2.84, 0.82, 0., Model::award);
                m.place(2.84, -2.61, 0., Model::award);
                for x in [-0.67, 0.67] {
                    m.place(x, 0.97, 0., Model::chair);
                }
                m.bevel(0x7051be, [0., 0.016, 0.], [4.53, 0.015, 4.14], 0.005);
                m.place(2.94, -0.48, -1., Model::sofa);
                m.place(-2.87, 2.77, 0., Model::tree);
            }
            id => m.department(id),
        }
        m
    }
}

const NAVY: u32 = 0x203661;
impl Model {
    fn department(&mut self, id: &str) {
        self.place(0., -2.965, 0., Self::screen);
        match id {
            "hq" | "radar" | "library" => {
                self.place(1.867, 0.446, 0., |m| m.rug(1.937, 4.583, NAVY));
                self.place(-0.967, 0.68, 0., |m| match id {
                    "radar" => m.radar(),
                    "library" => m.network(),
                    _ => {
                        m.drum(INK, [0., 0.08, 0.], 1.38, 0.16);
                        m.drum(ICE, [0., 0.18, 0.], 1.24, 0.045);
                        m.drum(STEEL, [0., 0.24, 0.], 1.18, 0.09);
                        m.shape(
                            ICE,
                            [0., 1.5, 0.],
                            "box(1.3,1.3,1.3) | bevel(all,0.08) | rot(35,25,35)".into(),
                        );
                        m.shape(
                            BLUE,
                            [0., 1.5, 0.],
                            "box(1.33,1.33,1.33) | bevel(all,0.15) | rot(35,25,35)".into(),
                        );
                        for i in 0..12 {
                            m.place(0., 0., i as f32 / 3., |m| {
                                m.block(
                                    if i % 3 == 0 { SUN } else { ICE },
                                    [1.07, 0.308, 0.],
                                    [0.16, 0.04, 0.047],
                                )
                            });
                        }
                        m.shape(
                            MINT,
                            [0., 1.53, 0.],
                            "torus(1.256,0.026,segs=40,rings=6) | rot(30,14,0)".into(),
                        );
                    }
                });
                for (i, z) in [-0.98, 1.14].into_iter().enumerate() {
                    self.place(1.867, z, 0., |m| m.desk(i + 2));
                }
                if id == "library" {
                    for z in [-1.63, -0.688, 0.254, 1.196] {
                        self.place(-2.797, z, 1., Self::server);
                    }
                } else {
                    self.place(-1.233, -1.624, 0., Self::terminal);
                    if id == "radar" {
                        for (x, z, h) in
                            [(0.5, 0.4, 0.77), (-0.39, 0.86, 0.31), (-0.56, -0.48, 1.12)]
                        {
                            self.rod(
                                MINT,
                                [x - 0.967, 1.085, z + 0.68],
                                [x - 0.967, 1.085 + h, z + 0.68],
                                0.013,
                            );
                            self.ball(SUN, [x - 0.967, 1.085 + h, z + 0.68], 0.08);
                        }
                    }
                }
            }
            "finance" => {
                self.place(-2.072, -0.94, 0.33, Self::safe);
                self.place(0.27, -1.12, 0., |m| m.desk(5));
                self.place(1.935, 0.953, 0., |m| m.desk(0));
                self.place(-1.018, 2.08, 2., Self::sofa);
                self.place(-2.181, 0.707, 0., Self::printer);
            }
            "knowledge" | "alerts" => {
                let library = id == "knowledge";
                for z in [-1.344, 0.371] {
                    self.place(
                        -2.779,
                        z,
                        1.,
                        if library { Self::shelf } else { Self::server },
                    );
                }
                self.place(0., -0.65, 0., |m| {
                    m.rug(4.44, 2.56, if library { 0x3e615b } else { 0x982e45 })
                });
                for (i, x) in [-0.97, 1.066].into_iter().enumerate() {
                    self.place(x, -1.053, 0., |m| m.desk(i + 1));
                }
                if library {
                    self.place(-0.936, 2.359, 2., Self::sofa);
                    self.drum(INK, [-0.865, 0.291, 1.286], 0.184, 0.547);
                    self.drum(WOOD, [-0.865, 0.59, 1.286], 0.556, 0.083);
                    self.place(-0.865, 1.286, 0., |m| m.raised(0.633, Self::books));
                    self.place(2.883, -0.548, -1., Self::shelf);
                    self.place(1.151, 1.596, 0., Self::lamp);
                } else {
                    self.place(2.497, 0.882, 0., Self::beacon);
                    self.place(-0.625, 1.4, 0., Self::terminal);
                    for i in -5..=5 {
                        self.place(i as f32 * 0.318 - 0.625, 2.075, 0.4, |m| {
                            m.block(SUN, [0., 0.021, 0.], [0.121, 0.013, 0.394])
                        });
                    }
                }
            }
            "sales" | "orders" => {
                self.place(0., -0.945, 0., |m| {
                    m.rug(5.944, 2.12, if id == "sales" { 0xac5a2c } else { 0xb14b28 })
                });
                for i in 0..3 {
                    self.place((i as f32 - 1.) * 1.903, -1.262, 0., |m| m.desk(i + 2));
                }
                if id == "orders" {
                    self.place(-0.643, 1.661, 0., Self::conveyor);
                    self.place(1.949, 1.249, 1., |m| m.person(2, false));
                } else {
                    self.place(-0.058, 1.029, 0., Self::reception);
                    for i in 0..3 {
                        self.place(i as f32 * 1.26 - 1.534, 2.246, 0., |m| {
                            m.person(i + 2, false)
                        });
                    }
                }
            }
            "product" | "qa" => {
                let qa = id == "qa";
                self.place(0., -0.886, 0., |m| {
                    m.rug(5.933, 2.33, if qa { 0x6a4896 } else { 0x453499 })
                });
                for (i, x) in [-1.875, 0., 1.875].into_iter().enumerate() {
                    self.place(x, -1.226, 0., |m| m.desk(i + 3));
                }
                self.place(-0.849, 1.198, 0., |m| m.desk(1));
                self.place(
                    1.474,
                    1.402,
                    -0.126,
                    if qa {
                        Self::device_lab
                    } else {
                        Self::prototype
                    },
                );
                if !qa {
                    self.place(-2.86, 1.448, 1., Self::board);
                }
            }
            "support" => {
                for x in [-1.277, 1.277] {
                    self.place(x, 0.191, 0., |m| m.rug(2.224, 4.893, 0x166778));
                    for (i, z) in [-1.232, 1.135].into_iter().enumerate() {
                        self.place(x, z, 0., |m| {
                            m.desk([2, 5][i]);
                            m.rod(INK, [0.337, 1.32, 0.762], [0.234, 1.235, 0.407], 0.021);
                            m.ball(INK, [0.234, 1.235, 0.407], 0.054);
                            m.bevel(0x215369, [0., 0.851, -0.528], [1.987, 1.446, 0.142], 0.048);
                            for side in [-1., 1.] {
                                m.bevel(
                                    0x266079,
                                    [side * 0.943, 0.834, 0.025],
                                    [0.099, 1.412, 1.117],
                                    0.033,
                                );
                                m.block(MINT, [side * 0.943, 1.555, 0.025], [0.055, 0.029, 1.034]);
                            }
                            m.ball(if i == 0 { MINT } else { SUN }, [0.919, 1.68, -0.53], 0.099);
                        });
                    }
                }
            }
            _ => panic!("Missing room {id}"),
        }
    }
    fn globe(&mut self, r: f32) {
        self.drum(INK, [0., 0.12, 0.], r * 1.14, 0.24);
        self.drum(ICE, [0., 0.26, 0.], r, 0.052);
        self.drum(STEEL, [0., 0.36, 0.], r * 0.95, 0.17);
        self.drum(0x0dd9f5, [0., 0.45, 0.], r * 0.8, 0.04);
        let p = [0., 0.65 + r, 0.];
        self.shape(0x1465ce, p, format!("icosphere({},subdiv=2)", r * 0.96));
        for i in 0..6 {
            self.shape(
                ICE,
                p,
                format!("torus({r},0.022,segs=32,rings=6) | rot(90,0,{})", i * 30),
            );
        }
        for k in -2..=2 {
            let h = k as f32 * 0.32;
            self.shape(
                ICE,
                [0., p[1] + h * r, 0.],
                format!("torus({},0.021,segs=32,rings=6)", r * (1. - h * h).sqrt()),
            );
        }
        self.shape(
            SUN,
            p,
            format!("torus({},0.05,segs=32,rings=6) | rot(22,-18,0)", r * 1.28),
        );
    }
    fn hub(&mut self) {
        self.drum(0x283c85, [0., 0.03, 0.], 3.23, 0.04);
        self.shape(
            ICE,
            [0., 0.062, 0.],
            "torus(3.12,0.034,segs=64,rings=6)".into(),
        );
        self.globe(1.57);
        for i in 0..24 {
            self.place(0., 0., i as f32 / 6., |m| {
                let c = if i % 3 == 0 { SUN } else { ICE };
                m.block(c, [2.93, 0.077, 0.], [0.25, 0.039, 0.069]);
                if i % 4 == 0 {
                    m.drum(INK, [2.34, 0.323, 0.], 0.156, 0.544);
                    m.ball(c, [2.34, 0.653, 0.], 0.134);
                }
            });
        }
        for x in [-5., 5.] {
            self.place(x, 2.99, 0., Self::terminal);
        }
        for x in [-4.53, 0., 4.53] {
            self.place(x, -3.39, 0., Self::screen);
        }
        for n in 0..4 {
            let s = if n < 2 { -1. } else { 1. };
            self.place(
                4.76 * s,
                if n % 2 == 0 { -1.18 } else { 1.02 },
                -s * 0.35,
                |m| m.desk(n),
            );
        }
        for (x, n) in [(-1., 1), (1., 4)] {
            self.place(x, 2.69, x * 0.24, |m| m.person(n, false));
        }
    }
    fn meeting(&mut self) {
        self.place(0., -3.42, 0., Self::screen);
        self.bevel(0x4346aa, [0., 0.032, 0.], [6.68, 0.04, 4.76], 0.012);
        self.bevel(WOOD, [0., 0.79, 0.], [5.52, 0.14, 1.83], 0.062);
        for s in [-1., 1.] {
            self.block(INK, [2.15 * s, 0.371, 0.], [0.18, 0.74, 1.35]);
            for i in 0..4 {
                self.place((i as f32 - 1.5) * 1.32, s * 1.26, 1. - s, |m| {
                    m.chair();
                    if i % 2 == 0 || s < 0. {
                        m.person(i + 2, true)
                    }
                });
            }
        }
        self.block(INK, [0., 0.878, 0.], [3.1, 0.03, 0.19]);
        for i in 0..4 {
            let x = (i as f32 - 1.5) * 1.32;
            for s in [-1., 1.] {
                if i % 2 == 0 {
                    self.place(x, 0.545 * s, 1. - s, Self::laptop);
                } else {
                    self.block(MILK, [x, 0.87, 0.542 * s], [0.44, 0.017, 0.314]);
                    self.block(BLUE, [x + 0.114, 0.888, 0.542 * s], [0.027, 0.022, 0.243]);
                }
                self.drum(0x79c6f7, [x - 0.467, 0.969, 0.504 * s], 0.072, 0.215);
            }
        }
        for x in [-1.201, 0., 1.201] {
            self.drum(INK, [x, 0.965, 0.], 0.184, 0.135);
            self.drum(MINT, [x, 1.029, 0.], 0.151, 0.031);
            self.drum(STEEL, [x, 1.048, 0.], 0.12, 0.014);
        }
        self.place(-3.693, 0.152, 1., Self::board);
    }
    fn lounge(&mut self) {
        self.bevel(0xffd692, [-2.67, 0.045, 0.51], [5.6, 0.061, 5.75], 0.02);
        self.place(-2.78, -1.29, 0., Self::sofa);
        self.place(-4.76, 0.86, 1., Self::sofa);
        self.drum(INK, [-2.49, 0.28, 0.66], 0.48, 0.46);
        self.drum(MILK, [-2.49, 0.55, 0.66], 0.95, 0.11);
        self.drum(SUN, [-2.68, 0.75, 0.66], 0.105, 0.28);
        self.place(-1., 1.62, 1., |m| m.person(2, false));
        self.place(-1.32, 2.61, 1.62, |m| m.person(4, false));
        self.place(-2.71, -3.36, 0., Self::screen);
        for x in [1.32, 4.43] {
            for z in [0., 1.78] {
                self.block(INK, [x, 0.42, z], [0.2, 0.84, 0.2]);
            }
        }
        self.bevel(0x7d3e2d, [2.88, 0.84, 0.89], [3.77, 0.27, 2.32], 0.075);
        self.block(0x008663, [2.88, 0.984, 0.89], [3.48, 0.034, 2.05]);
        for x in [1.16, 2.88, 4.6] {
            for z in [-0.08, 1.86] {
                self.drum(INK, [x, 1.01, z], 0.104, 0.022);
            }
        }
        for (i, c) in [PINK, BLUE, SUN, MILK, INK].into_iter().enumerate() {
            self.ball(
                c,
                [
                    1.87 + i as f32 * 0.51,
                    1.087,
                    [0.7, 0.98, 1.38, 0.32, 1.1][i],
                ],
                0.089,
            );
        }
        self.block(STEEL, [2.88, 0.53, -2.67], [4.78, 1.06, 0.83]);
        self.block(WOOD, [2.88, 1.11, -2.67], [5., 0.13, 1.]);
        self.place(2.88, -2.67, 0., Self::coffee_bar);
        self.rod(WOOD, [1.404, 1.064, 1.794], [3.61, 1.064, 1.434], 0.037);
        self.place(-2.171, 0.659, 0., |m| m.raised(0.61, Self::books));
        for i in 0..4 {
            let x = 1.12 + i as f32 * 1.16;
            self.drum(INK, [x, 0.38, -1.7], 0.08, 0.76);
            self.drum(INK, [x, 0.06, -1.7], 0.29, 0.12);
            self.drum(PINK, [x, 0.79, -1.7], 0.33, 0.16);
            if i == 0 || i == 3 {
                self.drum(MILK, [x, 1.31, -2.45], 0.113, 0.263);
            }
        }
    }
}
