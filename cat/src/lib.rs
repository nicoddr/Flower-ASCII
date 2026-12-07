use core::f32::consts::PI;

/// Primary ASCII optical density ramp ordered sparse -> dense on pure #000000 black.
pub const DENSITY_RAMP: [u8; 8] = [b';', b':', b'=', b'+', b'*', b'%', b'#', b'@'];

const MAX_COLS: usize = 280;
const MAX_ROWS: usize = 180;

// Window opening bounds in world space (snow falls strictly inside this frame)
const WIN_LEFT: f32 = -0.82;
const WIN_RIGHT: f32 = 0.84;
const WIN_BOTTOM: f32 = -0.15;
const WIN_TOP: f32 = 0.84;

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    #[inline]
    const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    #[inline]
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[inline]
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    #[inline]
    fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    #[inline]
    fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    #[inline]
    fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    #[inline]
    fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    #[inline]
    fn normalize(self) -> Self {
        let l = self.len();
        if l > 1e-6 {
            self.scale(1.0 / l)
        } else {
            Self::new(0.0, 0.0, 1.0)
        }
    }
}

#[derive(Clone, Copy)]
struct Mat3 {
    c0: Vec3,
    c1: Vec3,
    c2: Vec3,
}

impl Mat3 {
    #[inline]
    fn from_ypr(yaw: f32, pitch: f32, roll: f32) -> Self {
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let (sr, cr) = roll.sin_cos();

        Self {
            c0: Vec3::new(cr * cy - sr * sp * sy, sr * cy + cr * sp * sy, -cp * sy),
            c1: Vec3::new(-sr * cp, cr * cp, sp),
            c2: Vec3::new(cr * sy + sr * sp * cy, sr * sy - cr * sp * cy, cp * cy),
        }
    }

    #[inline]
    fn mul_vec(self, v: Vec3) -> Vec3 {
        Vec3::new(
            self.c0.x * v.x + self.c1.x * v.y + self.c2.x * v.z,
            self.c0.y * v.x + self.c1.y * v.y + self.c2.y * v.z,
            self.c0.z * v.x + self.c1.z * v.y + self.c2.z * v.z,
        )
    }
}

#[derive(Clone, Copy)]
struct Rgb {
    r: f32,
    g: f32,
    b: f32,
}

impl Rgb {
    #[inline]
    const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    #[inline]
    fn lerp(self, o: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        Self::new(
            self.r + (o.r - self.r) * t,
            self.g + (o.g - self.g) * t,
            self.b + (o.b - self.b) * t,
        )
    }

    #[inline]
    fn scale(self, s: f32) -> Self {
        Self::new(self.r * s, self.g * s, self.b * s)
    }

    #[inline]
    fn to_u8(self) -> (u8, u8, u8) {
        (
            self.r.clamp(0.0, 255.0) as u8,
            self.g.clamp(0.0, 255.0) as u8,
            self.b.clamp(0.0, 255.0) as u8,
        )
    }
}

#[derive(Clone, Copy)]
struct Palette {
    shadow: Rgb,
    mid: Rgb,
    bright: Rgb,
    highlight: Rgb,
}

impl Palette {
    #[inline]
    fn sample(&self, shade: f32, spec: f32, rim: f32) -> Rgb {
        let t = shade.clamp(0.0, 1.0);
        let mut col = if t < 0.50 {
            self.shadow.lerp(self.mid, t / 0.50)
        } else {
            self.mid.lerp(self.bright, (t - 0.50) / 0.50)
        };
        let light_touch = (spec * 1.1 + rim * 0.36).clamp(0.0, 1.0);
        if light_touch > 0.24 {
            let k = ((light_touch - 0.24) / 0.76).powf(0.95);
            col = col.lerp(self.highlight, (k * 0.90).clamp(0.0, 0.90));
        }
        col
    }
}

// --- Warm Indoor + Cool Snowy Winter Palettes ---

const PAL_WOOD_WARM: Palette = Palette {
    shadow: Rgb::new(72.0, 38.0, 22.0),
    mid: Rgb::new(146.0, 86.0, 44.0),
    bright: Rgb::new(212.0, 144.0, 82.0),
    highlight: Rgb::new(255.0, 218.0, 168.0),
};

const PAL_CURTAIN: Palette = Palette {
    shadow: Rgb::new(68.0, 22.0, 38.0),
    mid: Rgb::new(136.0, 46.0, 74.0),
    bright: Rgb::new(204.0, 96.0, 126.0),
    highlight: Rgb::new(246.0, 178.0, 196.0),
};

const PAL_CUSHION: Palette = Palette {
    shadow: Rgb::new(82.0, 24.0, 36.0),
    mid: Rgb::new(158.0, 54.0, 68.0),
    bright: Rgb::new(224.0, 108.0, 114.0),
    highlight: Rgb::new(252.0, 198.0, 192.0),
};

const PAL_LAMP_SHADE: Palette = Palette {
    shadow: Rgb::new(186.0, 104.0, 28.0),
    mid: Rgb::new(255.0, 176.0, 72.0),
    bright: Rgb::new(255.0, 226.0, 154.0),
    highlight: Rgb::new(255.0, 250.0, 232.0),
};

const PAL_MUG: Palette = Palette {
    shadow: Rgb::new(112.0, 48.0, 38.0),
    mid: Rgb::new(196.0, 96.0, 74.0),
    bright: Rgb::new(244.0, 166.0, 134.0),
    highlight: Rgb::new(255.0, 236.0, 222.0),
};

const PAL_BSH_COAT: Palette = Palette {
    shadow: Rgb::new(72.0, 82.0, 98.0),
    mid: Rgb::new(130.0, 144.0, 164.0),
    bright: Rgb::new(186.0, 198.0, 216.0),
    highlight: Rgb::new(236.0, 242.0, 250.0),
};

const PAL_BSH_DEEP: Palette = Palette {
    shadow: Rgb::new(54.0, 62.0, 76.0),
    mid: Rgb::new(104.0, 116.0, 134.0),
    bright: Rgb::new(156.0, 168.0, 186.0),
    highlight: Rgb::new(210.0, 220.0, 234.0),
};

const PAL_BSH_PLUSH: Palette = Palette {
    shadow: Rgb::new(102.0, 112.0, 128.0),
    mid: Rgb::new(162.0, 174.0, 192.0),
    bright: Rgb::new(212.0, 222.0, 236.0),
    highlight: Rgb::new(246.0, 250.0, 255.0),
};

const PAL_BSH_EAR_INNER: Palette = Palette {
    shadow: Rgb::new(82.0, 76.0, 88.0),
    mid: Rgb::new(138.0, 128.0, 142.0),
    bright: Rgb::new(184.0, 174.0, 186.0),
    highlight: Rgb::new(224.0, 218.0, 226.0),
};

const PAL_VASE: Palette = Palette {
    shadow: Rgb::new(72.0, 96.0, 102.0),
    mid: Rgb::new(136.0, 174.0, 178.0),
    bright: Rgb::new(204.0, 228.0, 228.0),
    highlight: Rgb::new(246.0, 252.0, 252.0),
};

const PAL_FLOWER_ROSE: Palette = Palette {
    shadow: Rgb::new(186.0, 74.0, 118.0),
    mid: Rgb::new(248.0, 142.0, 184.0),
    bright: Rgb::new(255.0, 206.0, 226.0),
    highlight: Rgb::new(255.0, 248.0, 252.0),
};

const PAL_FLOWER_PEACH: Palette = Palette {
    shadow: Rgb::new(196.0, 92.0, 64.0),
    mid: Rgb::new(255.0, 158.0, 118.0),
    bright: Rgb::new(255.0, 214.0, 184.0),
    highlight: Rgb::new(255.0, 248.0, 240.0),
};

const PAL_FLOWER_GOLD: Palette = Palette {
    shadow: Rgb::new(188.0, 132.0, 24.0),
    mid: Rgb::new(254.0, 208.0, 78.0),
    bright: Rgb::new(255.0, 240.0, 158.0),
    highlight: Rgb::new(255.0, 253.0, 240.0),
};

const PAL_LEAF: Palette = Palette {
    shadow: Rgb::new(24.0, 98.0, 56.0),
    mid: Rgb::new(62.0, 188.0, 106.0),
    bright: Rgb::new(134.0, 234.0, 162.0),
    highlight: Rgb::new(224.0, 246.0, 232.0),
};

const PAL_SNOW: Palette = Palette {
    shadow: Rgb::new(92.0, 134.0, 186.0),
    mid: Rgb::new(178.0, 212.0, 246.0),
    bright: Rgb::new(232.0, 244.0, 255.0),
    highlight: Rgb::new(255.0, 255.0, 255.0),
};

const PAL_PINE: Palette = Palette {
    shadow: Rgb::new(14.0, 44.0, 42.0),
    mid: Rgb::new(32.0, 86.0, 76.0),
    bright: Rgb::new(68.0, 136.0, 116.0),
    highlight: Rgb::new(196.0, 228.0, 240.0),
};

const PAL_RAT_FUR: Palette = Palette {
    shadow: Rgb::new(96.0, 74.0, 58.0),
    mid: Rgb::new(164.0, 134.0, 110.0),
    bright: Rgb::new(218.0, 190.0, 166.0),
    highlight: Rgb::new(250.0, 238.0, 226.0),
};

const PAL_RAT_BELLY: Palette = Palette {
    shadow: Rgb::new(152.0, 134.0, 116.0),
    mid: Rgb::new(218.0, 200.0, 182.0),
    bright: Rgb::new(248.0, 236.0, 222.0),
    highlight: Rgb::new(255.0, 252.0, 246.0),
};

const PAL_PINK_ACCENT: Palette = Palette {
    shadow: Rgb::new(168.0, 84.0, 104.0),
    mid: Rgb::new(240.0, 146.0, 168.0),
    bright: Rgb::new(255.0, 198.0, 210.0),
    highlight: Rgb::new(255.0, 238.0, 242.0),
};

#[derive(Clone, Copy)]
struct SubPixel {
    z: f32,
    lum: f32,
    r: u8,
    g: u8,
    b: u8,
    surface_id: u16,
    kind: u8, // 0 = empty, 1 = solid/organic, 2 = background sky/snow, 3 = forced icon glyph
    forced_glyph: u8,
}

impl SubPixel {
    const EMPTY: Self = Self {
        z: -1e9,
        lum: 0.0,
        r: 0,
        g: 0,
        b: 0,
        surface_id: 0,
        kind: 0,
        forced_glyph: 0,
    };
}

#[derive(Clone, Copy)]
struct CellSummary {
    z: f32,
    lum: f32,
    r: f32,
    g: f32,
    b: f32,
    surface_id: u16,
    kind: u8,
    coverage: u8,
    forced_glyph: u8,
}

impl CellSummary {
    const EMPTY: Self = Self {
        z: -1e9,
        lum: 0.0,
        r: 0.0,
        g: 0.0,
        b: 0.0,
        surface_id: 0,
        kind: 0,
        coverage: 0,
        forced_glyph: 0,
    };
}

#[derive(Clone, Copy)]
struct Snowflake {
    x0: f32,
    y0: f32,
    speed: f32,
    drift: f32,
    phase: f32,
    layer: u8, // 0 = far, 1 = mid, 2 = close
}

#[derive(Clone, Copy)]
struct Star {
    nx: f32,
    ny: f32,
    phase: f32,
    speed: f32,
    base_lum: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RatPhase {
    Hidden,
    ScurryIn,
    Sniff,
    Think,
    Startled,
    ScurryOut,
}

struct RatState {
    phase: RatPhase,
    timer: f32,
    x: f32,
    dir: f32,      // +1.0 facing/moving right, -1.0 facing/moving left
    stop_x: f32,   // X spot where the rat stops to sniff & think
    stride: f32,   // Running animation cycle
    sit_amt: f32,  // 0.0 = low scurrying posture, 1.0 = sitting upright thinking
    hop_y: f32,    // Startled jump offset
    visit_count: u32,
}

impl RatState {
    fn new() -> Self {
        Self {
            phase: RatPhase::Hidden,
            timer: 2.6, // First visit arrives promptly after opening cozy reveal
            x: -1.55,
            dir: 1.0,
            stop_x: -0.18,
            stride: 0.0,
            sit_amt: 0.0,
            hop_y: 0.0,
            visit_count: 0,
        }
    }

    fn is_visible(&self) -> bool {
        self.phase != RatPhase::Hidden
    }

    fn summon(&mut self) {
        if self.phase != RatPhase::Hidden {
            return;
        }
        self.start_visit();
    }

    fn start_visit(&mut self) {
        let n = self.visit_count;
        self.visit_count = self.visit_count.wrapping_add(1);
        // Alternate entry sides & thinking spots so every visit feels playful and alive
        self.dir = if n % 2 == 0 { 1.0 } else { -1.0 };
        self.x = if self.dir > 0.0 { -1.48 } else { 1.48 };
        self.stop_x = match n % 4 {
            0 => -0.16,
            1 => 0.22,
            2 => -0.44,
            _ => 0.04,
        };
        self.phase = RatPhase::ScurryIn;
        self.timer = 0.0;
        self.sit_amt = 0.0;
        self.hop_y = 0.0;
    }

    fn update(&mut self, dt: f32) {
        match self.phase {
            RatPhase::Hidden => {
                self.timer -= dt;
                self.sit_amt = 0.0;
                self.hop_y = 0.0;
                if self.timer <= 0.0 {
                    self.start_visit();
                }
            }
            RatPhase::ScurryIn => {
                let speed = 0.62;
                self.x += self.dir * speed * dt;
                self.stride += dt * 16.5;
                self.sit_amt = (self.sit_amt - dt * 5.0).max(0.0);
                self.hop_y = (self.stride.sin().abs()) * 0.014;
                let reached = if self.dir > 0.0 {
                    self.x >= self.stop_x
                } else {
                    self.x <= self.stop_x
                };
                if reached {
                    self.x = self.stop_x;
                    self.phase = RatPhase::Sniff;
                    self.timer = 0.85;
                    self.hop_y = 0.0;
                }
            }
            RatPhase::Sniff => {
                self.timer -= dt;
                self.sit_amt = (self.sit_amt + dt * 1.4).min(0.32);
                self.hop_y = 0.0;
                if self.timer <= 0.0 {
                    self.phase = RatPhase::Think;
                    self.timer = 3.2;
                }
            }
            RatPhase::Think => {
                self.timer -= dt;
                self.sit_amt = (self.sit_amt + dt * 3.4).min(1.0);
                self.hop_y = 0.0;
                if self.timer <= 0.0 {
                    self.phase = RatPhase::Startled;
                    self.timer = 0.72;
                }
            }
            RatPhase::Startled => {
                self.timer -= dt;
                let p = 1.0 - (self.timer / 0.72).clamp(0.0, 1.0);
                // Crisp little startled hop when noticing the cat staring!
                self.hop_y = (p * PI).sin().max(0.0) * 0.055;
                self.sit_amt = (1.0 - p * 0.65).clamp(0.35, 1.0);
                if self.timer <= 0.0 {
                    // Occasionally reverses back the way it came or dashes across to the opposite side!
                    if self.visit_count % 3 == 0 {
                        self.dir = -self.dir;
                    }
                    self.phase = RatPhase::ScurryOut;
                    self.timer = 0.0;
                    self.hop_y = 0.0;
                }
            }
            RatPhase::ScurryOut => {
                let speed = 1.02;
                self.x += self.dir * speed * dt;
                self.stride += dt * 24.0;
                self.sit_amt = (self.sit_amt - dt * 7.0).max(0.0);
                self.hop_y = (self.stride.sin().abs()) * 0.018;
                if self.x.abs() > 1.54 {
                    self.phase = RatPhase::Hidden;
                    // Varied cozy pause between visits (5.5s..7.8s)
                    self.timer = 5.5 + ((self.visit_count as f32) * 1.37).fract() * 2.3;
                    self.hop_y = 0.0;
                }
            }
        }
    }
}

/// Real-time 3D Cozy Winter Window ASCII Scene Engine.
pub struct SceneRenderer {
    cols: usize,
    rows: usize,
    char_aspect: f32,
    time: f32,
    intro_age: f32,
    snow_intensity: f32,

    pointer_x: f32,
    pointer_y: f32,
    pointer_active: bool,
    wind_push: f32,
    wind_vel: f32,

    cat_alert: f32, // 0.0 = cozy dozing, 1.0 = wide-eyed tracking the rat!
    rat: RatState,

    sub_buf: Vec<SubPixel>,
    cell_buf: Vec<CellSummary>,
    out_buf: Vec<u8>,
    ascii_text: Vec<u8>,
    flakes: Vec<Snowflake>,
    stars: Vec<Star>,
}

impl SceneRenderer {
    pub fn new(cols: usize, rows: usize) -> Self {
        let mut s = Self {
            cols: 0,
            rows: 0,
            char_aspect: 0.54,
            time: 0.0,
            intro_age: 0.0,
            snow_intensity: 1.0,
            pointer_x: 0.0,
            pointer_y: 0.0,
            pointer_active: false,
            wind_push: 0.0,
            wind_vel: 0.0,
            cat_alert: 0.0,
            rat: RatState::new(),
            sub_buf: Vec::new(),
            cell_buf: Vec::new(),
            out_buf: Vec::new(),
            ascii_text: Vec::new(),
            flakes: Vec::new(),
            stars: Vec::new(),
        };
        s.init_snow_and_stars();
        s.resize(cols, rows);
        s
    }

    pub fn resize(&mut self, cols: usize, rows: usize) {
        let c = cols.clamp(40, MAX_COLS);
        let r = rows.clamp(24, MAX_ROWS);
        if c == self.cols && r == self.rows {
            return;
        }
        self.cols = c;
        self.rows = r;
        self.sub_buf.resize((c * 2) * (r * 2), SubPixel::EMPTY);
        self.cell_buf.resize(c * r, CellSummary::EMPTY);
        self.out_buf.resize(c * r * 4, 0);
        self.ascii_text.reserve((c + 1) * r);
    }

    pub fn set_char_aspect(&mut self, aspect: f32) {
        self.char_aspect = aspect.clamp(0.35, 0.85);
    }

    pub fn set_snow(&mut self, strength: f32) {
        self.snow_intensity = strength.clamp(0.15, 2.2);
    }

    pub fn set_pointer(&mut self, nx: f32, ny: f32, active: bool) {
        self.pointer_x = nx.clamp(-1.2, 1.2);
        self.pointer_y = ny.clamp(-1.2, 1.2);
        self.pointer_active = active;
    }

    pub fn trigger_rat(&mut self) {
        self.rat.summon();
    }

    pub fn set_intro_instant(&mut self) {
        self.intro_age = 10.0;
    }

    pub fn rat_phase(&self) -> RatPhase {
        self.rat.phase
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn out_bytes(&self) -> &[u8] {
        &self.out_buf
    }

    pub fn build_ascii_text(&mut self) -> &[u8] {
        self.ascii_text.clear();
        for row in 0..self.rows {
            let mut last_non_space = 0usize;
            for col in 0..self.cols {
                let g = self.out_buf[(row * self.cols + col) * 4];
                if g != b' ' {
                    last_non_space = col + 1;
                }
            }
            for col in 0..last_non_space {
                self.ascii_text.push(self.out_buf[(row * self.cols + col) * 4]);
            }
            if row + 1 < self.rows {
                self.ascii_text.push(b'\n');
            }
        }
        &self.ascii_text
    }

    fn init_snow_and_stars(&mut self) {
        self.flakes.clear();
        let g = 1.324_717_96_f32;
        let a1 = 1.0 / g;
        let a2 = 1.0 / (g * g);

        // 110 multi-depth snowflakes strictly inside the snowy winter window
        for i in 1..=110usize {
            let fi = i as f32;
            let h1 = ((fi * 17.13).sin() * 41_231.5).fract().abs();
            let h2 = ((fi * 91.77).sin() * 19_487.3).fract().abs();
            let layer = (i % 3) as u8;
            let speed = match layer {
                0 => 0.14 + h1 * 0.08,
                1 => 0.24 + h1 * 0.12,
                _ => 0.36 + h1 * 0.16,
            };
            self.flakes.push(Snowflake {
                x0: (0.5 + a1 * fi).fract(),
                y0: (0.5 + a2 * fi).fract(),
                speed,
                drift: 0.08 + h2 * 0.10,
                phase: h1 * PI * 2.0,
                layer,
            });
        }

        // Subtle ambient winter stars outside + faint dark room dust
        self.stars.clear();
        for i in 1..=95usize {
            let fi = i as f32;
            let h1 = ((fi * 12.9898).sin() * 43_758.545).fract().abs();
            let h2 = ((fi * 78.233).sin() * 29_183.213).fract().abs();
            self.stars.push(Star {
                nx: (0.5 + a1 * fi).fract(),
                ny: (0.5 + a2 * fi).fract(),
                phase: h1 * PI * 2.0,
                speed: 0.5 + h2 * 1.1,
                base_lum: 0.32 + h1 * 0.64,
            });
        }
    }

    pub fn render(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        self.intro_age = (self.intro_age + dt).min(12.0);

        // Update autonomous rat state machine
        self.rat.update(dt);

        // Smooth cat alertness: wakes wide-eyed when the rat is visible!
        let target_alert = if self.rat.is_visible() && self.rat.x.abs() < 1.22 {
            1.0
        } else {
            0.0
        };
        let alert_rate = if target_alert > self.cat_alert { 5.5 } else { 1.6 };
        self.cat_alert += (target_alert - self.cat_alert) * (dt * alert_rate).min(1.0);

        // Pointer breeze spring physics
        let target_push = if self.pointer_active {
            (-self.pointer_x * 0.24).clamp(-0.26, 0.26)
        } else {
            0.0
        };
        let accel = (target_push - self.wind_push) * 12.0 - self.wind_vel * 5.0;
        self.wind_vel += accel * dt;
        self.wind_push += self.wind_vel * dt;

        self.sub_buf.fill(SubPixel::EMPTY);

        // Warm opening lamp glow fade-in over first ~1.6s
        let lamp_warmth = ease_out_cubic((self.intro_age / 1.5).clamp(0.15, 1.0));
        let lamp_flicker = 1.0 + 0.025 * (self.time * 3.1).sin() + 0.015 * (self.time * 7.3).cos();
        let lamp_power = lamp_warmth * lamp_flicker;

        // Dual lighting: warm golden indoor lamp from upper-left + cool blue moonlight from window back-right!
        let warm_light = Vec3::new(-0.68, 0.42, 0.60).normalize();
        let cool_light = Vec3::new(0.45, 0.52, 0.72).normalize();

        // 1. Exterior snowy winter landscape through the cottage window
        self.render_snowy_outside();

        // 2. Cozy room architecture: warm timber frame, mullions, snow ledges, curtains, sill & wainscot
        self.render_window_and_room(lamp_power, warm_light, cool_light);

        // 3. Cozy warm table lamp & steaming tea mug on the left sill
        self.render_cozy_lamp(lamp_power, warm_light, cool_light);
        self.render_steaming_mug(lamp_power, warm_light, cool_light);

        // 4. Plush knitted cushion + Detailed ginger-cream tabby cat laying by the window
        self.render_cushion_and_cat(lamp_power, warm_light, cool_light);

        // 5. Detailed pastel flowers in a ceramic vase right next to the cat
        self.render_flowers_in_vase(lamp_power, warm_light, cool_light);

        // 6. Curious visiting rat + expressive thinking bubble (`?` -> `!`) in the foreground
        if self.rat.is_visible() {
            self.render_rat(lamp_power, warm_light, cool_light);
        }

        // 7. Resolve 2×2 Z-buffer -> regular ASCII grid + subtle ambient outer stars
        self.resolve_grid();
    }

    /// Snowy night landscape framed strictly inside the window panes.
    fn render_snowy_outside(&mut self) {
        let t = self.time;

        // A. Deep twilight-indigo winter sky horizon glow (lower half of window only, sparse & dark)
        let sky_cols = 76;
        let sky_rows = 46;
        for ir in 0..=sky_rows {
            let v = ir as f32 / sky_rows as f32;
            let wy = WIN_BOTTOM + v * (WIN_TOP - WIN_BOTTOM);
            // Subtle horizon mist near bottom of window, pitch black night sky near top
            let glow = (1.0 - v).powf(2.4) * 0.24;
            if glow < 0.04 {
                continue;
            }
            for ic in 0..=sky_cols {
                let u = ic as f32 / sky_cols as f32;
                let wx = WIN_LEFT + u * (WIN_RIGHT - WIN_LEFT);
                let col = Rgb::new(18.0, 36.0, 74.0).lerp(Rgb::new(42.0, 72.0, 122.0), (1.0 - v).powf(1.5));
                self.plot_3d(Vec3::new(wx, wy, -0.90), glow, col, 10, 2);
            }
        }

        // B. Glowing pale-silver crescent moon in the clear upper-left winter sky pane!
        let mx = -0.48;
        let my = 0.65;
        let mr = 0.112;
        for ir in -13..=13 {
            for ic in -13..=13 {
                let dx = ic as f32 / 13.0 * mr;
                let dy = ir as f32 / 13.0 * mr;
                let d1 = (dx * dx + dy * dy).sqrt();
                if d1 > mr {
                    continue;
                }
                // Carve crescent cutout on upper-right
                let cdx = dx - mr * 0.42;
                let cdy = dy - mr * 0.14;
                let d2 = (cdx * cdx + cdy * cdy).sqrt();
                if d2 < mr * 0.84 {
                    continue;
                }
                let rim = (1.0 - d1 / mr).clamp(0.0, 1.0);
                let lum = 0.76 + 0.24 * rim.sqrt();
                let col = Rgb::new(224.0, 238.0, 255.0).lerp(Rgb::new(255.0, 254.0, 240.0), rim);
                self.plot_3d(Vec3::new(mx + dx, my + dy, -0.85), lum, col, 12, 1);
            }
        }

        // C. Rolling moonlit snow hills outside the window (kept low behind cat so cat pops crisply)
        for ic in 0..=96 {
            let u = ic as f32 / 96.0;
            let wx = WIN_LEFT + u * (WIN_RIGHT - WIN_LEFT);
            let hill_back = 0.04 + 0.065 * (wx * 2.3 + 0.5).sin() + 0.03 * (wx * 4.5).cos();
            let hill_front = -0.04 + 0.045 * (wx * 3.0 - 0.8).sin();

            // Far snowy ridge
            for ir in 0..=12 {
                let f = ir as f32 / 12.0;
                let wy = WIN_BOTTOM + f * (hill_back - WIN_BOTTOM);
                if wy < WIN_BOTTOM || wy > WIN_TOP {
                    continue;
                }
                let shade = 0.30 + 0.44 * f * f;
                let col = PAL_SNOW.sample(shade * 0.82, 0.0, 0.15 * f);
                self.plot_3d(Vec3::new(wx, wy, -0.72), shade * 0.78, col, 14, 1);
            }

            // Near snowy drift
            for ir in 0..=10 {
                let f = ir as f32 / 10.0;
                let wy = WIN_BOTTOM + f * (hill_front - WIN_BOTTOM);
                if wy < WIN_BOTTOM || wy > WIN_TOP {
                    continue;
                }
                let shade = 0.48 + 0.46 * f;
                let col = PAL_SNOW.sample(shade, 0.25 * f, 0.20 * f);
                self.plot_3d(Vec3::new(wx, wy, -0.58), shade, col, 15, 1);
            }
        }

        // D. 4 Distinct snow-laden evergreen winter pine trees rising cleanly in open panes
        let pines: [(f32, f32, f32, f32, f32, u16); 4] = [
            (-0.68, -0.04, -0.62, 0.17, 0.56, 20),
            (-0.42, 0.02, -0.68, 0.13, 0.44, 21),
            (0.24, 0.00, -0.64, 0.16, 0.58, 22),
            (0.68, -0.04, -0.66, 0.15, 0.52, 23),
        ];

        for &(px, py, pz, base_w, h, id) in &pines {
            for tier in 0..4 {
                let tf = tier as f32 / 4.0;
                let ty0 = py + h * (0.12 + tf * 0.22);
                let ty1 = py + h * (0.42 + tf * 0.20);
                let tw = base_w * (1.0 - tf * 0.24);
                for iv in 0..=13 {
                    let v = iv as f32 / 13.0;
                    let wy = ty0 + (ty1 - ty0) * v;
                    if wy < WIN_BOTTOM || wy > WIN_TOP {
                        continue;
                    }
                    let hw = tw * (1.0 - v * 0.88);
                    let steps_u = ((hw * 95.0) as i32).max(3);
                    for iu in -steps_u..=steps_u {
                        let u = iu as f32 / steps_u as f32;
                        let wx = px + u * hw;
                        if wx < WIN_LEFT || wx > WIN_RIGHT {
                            continue;
                        }
                        let snow_cap = v > 0.52 || (v > 0.34 && u < -0.15);
                        if snow_cap {
                            let lum = (0.68 + 0.30 * v - 0.08 * u).clamp(0.50, 0.98);
                            let col = PAL_SNOW.sample(lum, 0.35, 0.25);
                            self.plot_3d(Vec3::new(wx, wy, pz + 0.01), lum, col, id + 40, 1);
                        } else {
                            let lum = (0.24 + 0.28 * (1.0 - u.abs())).clamp(0.16, 0.58);
                            let col = PAL_PINE.sample(lum, 0.0, 0.05);
                            self.plot_3d(Vec3::new(wx, wy, pz), lum, col, id, 1);
                        }
                    }
                }
            }
        }

        // E. Abundant multi-layered animated falling snowflakes strictly clipped inside the window!
        let wind_x = (0.14 + 0.22 * self.snow_intensity) + self.wind_push * 0.7;
        let active_flakes = ((self.flakes.len() as f32) * (0.58 + 0.42 * self.snow_intensity).min(1.0)) as usize;
        let count = active_flakes.max(40).min(self.flakes.len());
        for i in 0..count {
            let flake = self.flakes[i];
            let fall_t = t * flake.speed * (0.65 + 0.45 * self.snow_intensity);
            let fy = (flake.y0 - fall_t).rem_euclid(1.0);
            let sway = (t * (1.2 + flake.layer as f32 * 0.4) + flake.phase).sin() * (0.022 + flake.drift * 0.14);
            let fx = (flake.x0 + fall_t * wind_x * 0.55 + sway).rem_euclid(1.0);

            let wx = WIN_LEFT + 0.015 + fx * (WIN_RIGHT - WIN_LEFT - 0.03);
            let wy = WIN_BOTTOM + 0.015 + fy * (WIN_TOP - WIN_BOTTOM - 0.03);

            let (z, lum, glyph) = match flake.layer {
                0 => (-0.46, 0.64, b'.'),
                1 => (-0.42, 0.84, if i % 2 == 0 { b'+' } else { b':' }),
                _ => (-0.38, 0.98, b'*'),
            };
            let col = Rgb::new(212.0, 234.0, 255.0).lerp(Rgb::new(255.0, 255.0, 255.0), lum);
            self.plot_3d_glyph(Vec3::new(wx, wy, z), lum, col, 60 + flake.layer as u16, 3, glyph);
        }
    }

    /// Cozy wooden window frame, mullions with exterior snow ledges, pleated curtains, windowsill & room vignette.
    fn render_window_and_room(&mut self, lamp_power: f32, warm_light: Vec3, cool_light: Vec3) {
        // A. Soft cozy amber wall ambiance around the window (clean dark contrast below sill for the rat!)
        let lamp_pos = Vec3::new(-1.02, 0.26, 0.08);
        for ir in 0..=44 {
            let wy = -0.76 + (ir as f32 / 44.0) * 1.66;
            for ic in 0..=72 {
                let wx = -1.28 + (ic as f32 / 72.0) * 2.56;
                if wx > WIN_LEFT - 0.02 && wx < WIN_RIGHT + 0.02 && wy > WIN_BOTTOM - 0.02 && wy < WIN_TOP + 0.02 {
                    continue;
                }
                // Keep lower zone beneath windowsill darker so the rat, thought bubble & cat tail pop dramatically!
                if wy < -0.32 {
                    continue;
                }
                let dx = wx - lamp_pos.x;
                let dy = wy - lamp_pos.y;
                let dist = (dx * dx + dy * dy * 1.1).sqrt();
                let edge_fade = (1.0 - (wx.abs() / 1.32).powf(2.6)).clamp(0.0, 1.0)
                    * (1.0 - (wy.abs() / 0.94).powf(2.6)).clamp(0.0, 1.0);
                let lamp_falloff = (1.0 / (1.0 + dist * dist * 2.4)) * lamp_power;
                let lum = (lamp_falloff * 0.36 + 0.05) * edge_fade;
                if lum < 0.08 {
                    continue;
                }
                let col = Rgb::new(54.0, 28.0, 18.0).lerp(Rgb::new(192.0, 110.0, 50.0), (lamp_falloff * 1.15).clamp(0.0, 1.0));
                self.plot_3d(Vec3::new(wx, wy, -0.32), lum, col, 100, 2);
            }
        }

        // B. Warm timber window frame & higher transom bar (gives cat head & ears clear open sky behind them!)
        let frame_t = 0.050;
        self.render_wood_bar(WIN_LEFT - frame_t, WIN_LEFT, WIN_BOTTOM, WIN_TOP + frame_t, -0.22, lamp_power, warm_light, cool_light, 110);
        self.render_wood_bar(WIN_RIGHT, WIN_RIGHT + frame_t, WIN_BOTTOM, WIN_TOP + frame_t, -0.22, lamp_power, warm_light, cool_light, 111);
        self.render_wood_bar(WIN_LEFT - frame_t, WIN_RIGHT + frame_t, WIN_TOP, WIN_TOP + frame_t, -0.21, lamp_power, warm_light, cool_light, 112);

        let mid_x = 0.02;
        let mid_y = 0.44;
        self.render_wood_bar(mid_x - 0.018, mid_x + 0.018, WIN_BOTTOM, WIN_TOP, -0.23, lamp_power, warm_light, cool_light, 113);
        self.render_wood_bar(WIN_LEFT, WIN_RIGHT, mid_y - 0.018, mid_y + 0.016, -0.23, lamp_power, warm_light, cool_light, 114);

        // Fluffy exterior snow piled on the transom bar & exterior bottom glass edge
        for ic in 0..=86 {
            let u = ic as f32 / 86.0;
            let wx = WIN_LEFT + 0.01 + u * (WIN_RIGHT - WIN_LEFT - 0.02);
            let h_mid = 0.022 + 0.014 * (wx * 9.0).sin().abs();
            for ir in 0..=5 {
                let f = ir as f32 / 5.0;
                let wy = mid_y + 0.015 + f * h_mid;
                let lum = 0.72 + 0.26 * f;
                let col = PAL_SNOW.sample(lum, 0.25, 0.2);
                self.plot_3d(Vec3::new(wx, wy, -0.25), lum, col, 116, 1);
            }
            let h_bot = 0.026 + 0.016 * (wx * 7.5 + 1.2).cos().abs();
            for ir in 0..=5 {
                let f = ir as f32 / 5.0;
                let wy = WIN_BOTTOM + f * h_bot;
                let lum = 0.68 + 0.28 * f;
                let col = PAL_SNOW.sample(lum, 0.3, 0.2);
                self.plot_3d(Vec3::new(wx, wy, -0.26), lum, col, 117, 1);
            }
        }

        // C. Pleated cozy burgundy curtains framing outer edges cleanly (leaving flowers & lamp unobstructed!)
        let curtain_sway = (self.time * 0.85).sin() * 0.012 + self.wind_push * 0.04;
        self.render_curtain(-1.26, -0.96, -0.18, 0.89, -1.0, curtain_sway, lamp_power, warm_light, cool_light, 120);
        self.render_curtain(0.84, 1.24, -0.18, 0.89, 1.0, curtain_sway, lamp_power, warm_light, cool_light, 121);

        // D. Wide warm wooden windowsill
        self.render_windowsill(lamp_power, warm_light, cool_light);

        // E. Cozy foreground wooden floorboards right under the rat's paws (`y = -0.84 .. -0.71`)
        for ir in 0..=11 {
            let v = ir as f32 / 11.0;
            let wy = -0.85 + v * 0.13;
            let plank_seam = if ir == 4 || ir == 8 { 0.62 } else { 1.0 };
            for ic in 0..=116 {
                let u = ic as f32 / 116.0;
                let wx = -1.24 + u * 2.48;
                let edge = (1.0 - (wx.abs() / 1.28).powf(3.2)).clamp(0.0, 1.0);
                let warm_fall = (1.0 / (1.0 + ((wx + 0.6) * 0.75).powi(2))) * lamp_power;
                let grain = 0.88 + 0.12 * (wx * 16.0 + v * 5.0).sin();
                let lum = (0.20 + 0.28 * v + 0.26 * warm_fall) * edge * grain * plank_seam;
                let col = PAL_WOOD_WARM.sample(lum, 0.12 * v, 0.06);
                self.plot_3d(Vec3::new(wx, wy, 0.24 + v * 0.05), lum, col, 130, 1);
            }
        }
    }

    fn render_wood_bar(
        &mut self,
        x0: f32,
        x1: f32,
        y0: f32,
        y1: f32,
        z: f32,
        lamp_power: f32,
        warm_light: Vec3,
        cool_light: Vec3,
        id: u16,
    ) {
        let steps_x = (((x1 - x0) * 60.0) as usize).max(5);
        let steps_y = (((y1 - y0) * 60.0) as usize).max(5);
        for iy in 0..=steps_y {
            let vy = iy as f32 / steps_y as f32;
            let wy = y0 + (y1 - y0) * vy;
            for ix in 0..=steps_x {
                let vx = ix as f32 / steps_x as f32;
                let wx = x0 + (x1 - x0) * vx;
                let nx = (vx - 0.5) * 0.5;
                let ny = (vy - 0.5) * 0.4;
                let n = Vec3::new(nx, ny, 0.90).normalize();
                let grain = 0.90 + 0.10 * ((wx * 22.0 + wy * 6.0).sin());
                let (lum, col) = shade_dual_light(
                    n,
                    Vec3::new(wx, wy, z),
                    &PAL_WOOD_WARM,
                    0.82 * grain,
                    0.28,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(Vec3::new(wx, wy, z), lum, col, id, 1);
            }
        }
    }

    fn render_curtain(
        &mut self,
        x0: f32,
        x1: f32,
        y0: f32,
        y1: f32,
        side_sign: f32,
        sway: f32,
        lamp_power: f32,
        warm_light: Vec3,
        cool_light: Vec3,
        id: u16,
    ) {
        let steps_y = 48usize;
        let steps_x = 24usize;
        for iy in 0..=steps_y {
            let v = iy as f32 / steps_y as f32;
            let wy = y0 + (y1 - y0) * v;
            // Gentle tie-back curve pinching slightly toward the outer wall near lower third
            let gather = (1.0 - ((v - 0.35) * 2.2).clamp(-1.0, 1.0).powi(2)) * 0.085;
            let local_x0 = if side_sign < 0.0 { x0 } else { x0 + gather };
            let local_x1 = if side_sign < 0.0 { x1 - gather } else { x1 };
            let draft = sway * (1.0 - v);

            for ix in 0..=steps_x {
                let u = ix as f32 / steps_x as f32;
                let wx = local_x0 + (local_x1 - local_x0) * u + draft;
                // Sculptural vertical fabric pleats
                let pleat_phase = u * PI * 5.0;
                let (sp, cp) = pleat_phase.sin_cos();
                let wz = -0.08 + 0.036 * cp;
                let n = Vec3::new(-sp * 0.65, 0.06, 0.75 + 0.20 * cp).normalize();
                let ao = 0.66 + 0.34 * (0.5 + 0.5 * cp);
                let (lum, col) = shade_dual_light(
                    n,
                    Vec3::new(wx, wy, wz),
                    &PAL_CURTAIN,
                    ao,
                    0.35,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(Vec3::new(wx, wy, wz), lum, col, id, 1);
            }
        }
    }

    fn render_windowsill(&mut self, lamp_power: f32, warm_light: Vec3, cool_light: Vec3) {
        // Top sunlit/lamplit wood surface + front beveled apron
        let steps_x = 126usize;
        for ix in 0..=steps_x {
            let u = ix as f32 / steps_x as f32;
            let wx = -1.16 + u * 2.30;

            // Top plane (y = -0.17, z = -0.14 .. +0.26)
            for iz in 0..=10 {
                let f = iz as f32 / 10.0;
                let wz = -0.14 + f * 0.40;
                let wy = -0.165 - f * 0.025;
                let n = Vec3::new(0.0, 0.92, 0.38).normalize();
                let grain = 0.92 + 0.08 * (wx * 16.0 + f * 3.0).sin();
                let (lum, col) = shade_dual_light(
                    n,
                    Vec3::new(wx, wy, wz),
                    &PAL_WOOD_WARM,
                    0.95 * grain,
                    0.45,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(Vec3::new(wx, wy, wz), lum, col, 125, 1);
            }

            // Sculpted front lip (y = -0.27 .. -0.19, z = +0.26)
            for iy in 0..=8 {
                let f = iy as f32 / 8.0;
                let wy = -0.275 + f * 0.088;
                let n = Vec3::new(0.0, (f - 0.5) * 0.45, 0.92).normalize();
                let grain = 0.88 + 0.12 * (wx * 24.0).cos();
                let bevel_ao = 0.68 + 0.32 * f;
                let (lum, col) = shade_dual_light(
                    n,
                    Vec3::new(wx, wy, 0.265),
                    &PAL_WOOD_WARM,
                    bevel_ao * grain,
                    0.35,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(Vec3::new(wx, wy, 0.265), lum, col, 126, 1);
            }
        }
    }

    /// Warm glowing table lamp on the left side of the sill — visual hero light source!
    fn render_cozy_lamp(&mut self, lamp_power: f32, warm_light: Vec3, cool_light: Vec3) {
        let lx = -0.96;
        let base_y = -0.17;
        let lz = 0.08;

        // Turned brass/ceramic lamp base (lathe surface)
        for iv in 0..=22 {
            let v = iv as f32 / 22.0;
            let y = base_y + v * 0.30;
            let r = 0.082 * (1.0 - v * 0.62) + 0.032 * (v * PI * 2.2).sin().abs() * (1.0 - v * 0.5);
            for iu in 0..=20 {
                let ang = -PI * 0.55 + (iu as f32 / 20.0) * PI * 1.10;
                let (sa, ca) = ang.sin_cos();
                let pos = Vec3::new(lx + r * sa, y, lz + r * ca);
                let n = Vec3::new(sa, 0.12, ca).normalize();
                let (lum, col) = shade_dual_light(
                    n,
                    pos,
                    &PAL_WOOD_WARM,
                    0.82 + 0.25 * v,
                    0.85,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(pos, lum, col, 140, 1);
            }
        }

        // Conical warm glowing lampshade (self-luminous amber-gold!)
        for iv in 0..=26 {
            let v = iv as f32 / 26.0;
            let y = base_y + 0.25 + v * 0.26;
            let r = 0.145 - v * 0.068;
            // Brightest warm glow near the lower/middle bulb region
            let bulb_glow = (0.72 + 0.34 * (1.0 - (v - 0.32).abs() * 1.4).clamp(0.0, 1.0)) * lamp_power;
            for iu in 0..=28 {
                let ang = -PI * 0.55 + (iu as f32 / 28.0) * PI * 1.10;
                let (sa, ca) = ang.sin_cos();
                let pos = Vec3::new(lx + r * sa, y, lz + r * ca);
                let shade = (bulb_glow * (0.72 + 0.28 * ca)).clamp(0.18, 1.0);
                let col = PAL_LAMP_SHADE.sample(shade, bulb_glow * 0.55 * ca, 0.25);
                self.plot_3d(pos, shade, col, 141, 1);
            }
        }
    }

    /// Steaming ceramic mug resting on the cozy sill beside the cat.
    fn render_steaming_mug(&mut self, lamp_power: f32, warm_light: Vec3, cool_light: Vec3) {
        let mx = -0.71;
        let my = -0.17;
        let mz = 0.17;
        let h = 0.115;
        let r_mug = 0.056;

        // Cylindrical mug body
        for iv in 0..=16 {
            let v = iv as f32 / 16.0;
            let y = my + v * h;
            let bulge = 1.0 + 0.08 * (v * PI).sin();
            for iu in 0..=20 {
                let ang = -PI * 0.55 + (iu as f32 / 20.0) * PI * 1.10;
                let (sa, ca) = ang.sin_cos();
                let pos = Vec3::new(mx + r_mug * bulge * sa, y, mz + r_mug * bulge * ca);
                let n = Vec3::new(sa, 0.08, ca).normalize();
                let (lum, col) = shade_dual_light(
                    n,
                    pos,
                    &PAL_MUG,
                    0.85 + 0.15 * v,
                    0.95,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(pos, lum, col, 150, 1);
            }
        }

        // Curved mug handle on left side
        for iv in 0..=14 {
            let v = iv as f32 / 14.0;
            let a = (v - 0.5) * PI;
            let hx = mx - r_mug - 0.032 * a.cos();
            let hy = my + h * 0.52 + 0.038 * a.sin();
            let pos = Vec3::new(hx, hy, mz + 0.01);
            let col = PAL_MUG.sample(0.68, 0.3, 0.1);
            self.plot_3d(pos, 0.65, col, 151, 1);
        }

        // Two rising curling wisps of cozy steam!
        let t = self.time;
        for wisp in 0..2 {
            let phase = wisp as f32 * 2.4;
            let x_off = (wisp as f32 - 0.5) * 0.038;
            for i in 0..=18 {
                let f = i as f32 / 18.0;
                let sy = my + h + 0.015 + f * 0.24;
                let sx = mx + x_off + (f * 7.5 - t * 2.2 + phase).sin() * (0.016 + f * 0.022) + self.wind_push * f * 0.12;
                let fade = (f * PI).sin() * (1.0 - f * 0.35) * lamp_power;
                if fade < 0.14 {
                    continue;
                }
                let col = Rgb::new(212.0, 204.0, 198.0).lerp(Rgb::new(255.0, 246.0, 232.0), fade);
                self.plot_3d(Vec3::new(sx, sy, mz + 0.02), fade * 0.44, col, 152 + wisp as u16, 2);
            }
        }
    }

    /// Plush knitted cushion + detailed ginger-cream tabby cat laying by the snowy window!
    fn render_cushion_and_cat(&mut self, lamp_power: f32, warm_light: Vec3, cool_light: Vec3) {
        let t = self.time;

        // A. Plush knitted cushion / blanket under the cat
        let cx = -0.06;
        let cy = -0.135;
        let cz = 0.14;
        for iv in 0..=16 {
            let phi = -PI * 0.42 + (iv as f32 / 16.0) * PI * 0.88;
            let (sp, cp) = phi.sin_cos();
            for iu in 0..=38 {
                let ang = -PI * 0.58 + (iu as f32 / 38.0) * PI * 1.16;
                let (sa, ca) = ang.sin_cos();
                let pos = Vec3::new(cx + 0.42 * cp * sa, cy + 0.068 * sp, cz + 0.18 * cp * ca);
                let n = Vec3::new(sa * cp * 0.5, sp * 0.85, ca * cp).normalize();
                // Subtle knitted waffle texture
                let knit = 0.86 + 0.14 * ((pos.x * 38.0).sin() * (pos.y * 44.0).cos());
                let (lum, col) = shade_dual_light(
                    n,
                    pos,
                    &PAL_CUSHION,
                    0.85 * knit,
                    0.25,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(pos, lum, col, 200, 1);
            }
        }

        // B. Cat dynamic physiology (gentle breathing, ear twitch, rat-tracking eyes & head tilt!)
        let breath = (t * 1.85).sin() * 0.011;
        let alert = self.cat_alert;

        // Look direction: tracks the rat when visible, or gently glances toward user cursor
        let look_target_x = if alert > 0.05 {
            self.rat.x
        } else if self.pointer_active {
            self.pointer_x * 0.9
        } else {
            -0.30
        };
        let head_turn = ((look_target_x - (-0.28)) * 0.36).clamp(-0.34, 0.42) * (0.25 + 0.75 * alert);
        let head_lift = alert * 0.028;

        // C. Plush cobby grey British Shorthair body (thick, velvety blue-grey teddy-bear loaf!)
        let bx = -0.05;
        let by = 0.005 + breath * 0.5;
        let bz = 0.16;
        let rx = 0.318;
        let ry = 0.182 + breath;
        let rz = 0.175;

        for iv in 0..=28 {
            let phi = -PI * 0.44 + (iv as f32 / 28.0) * PI * 0.92;
            let (sp, cp) = phi.sin_cos();
            for iu in 0..=44 {
                let ang = -PI * 0.56 + (iu as f32 / 44.0) * PI * 1.12;
                let (sa, ca) = ang.sin_cos();
                let arch = 0.022 * (-(sa + 0.12).powi(2) * 2.8).exp();
                let lx = rx * cp * sa;
                let ly = ry * sp + arch;
                let lz = rz * cp * ca;
                let pos = Vec3::new(bx + lx, by + ly, bz + lz);
                let n = Vec3::new(sa * cp / rx, sp / ry, ca * cp / rz).normalize();

                // Dense solid British Blue coat with soft plush shading (no bold tabby stripes!)
                let is_plush_chest = (sp < -0.26 && ca > 0.40) || (sa < -0.42 && sp < 0.05 && ca > 0.35);
                let is_deep_fold = sp > 0.35 && ((lx * 14.0).cos() > 0.65);
                let pal = if is_plush_chest {
                    &PAL_BSH_PLUSH
                } else if is_deep_fold {
                    &PAL_BSH_DEEP
                } else {
                    &PAL_BSH_COAT
                };

                // Fine dense plush short-hair velvet texture
                let velvet = 0.93 + 0.07 * ((lx * 74.0 + ly * 48.0).sin());
                let (mut lum, mut col) = shade_dual_light(
                    n,
                    pos,
                    pal,
                    0.94 * velvet,
                    0.34,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                // Cool snowy-moonlight silver sheen along the British Shorthair's plush back!
                if n.y > 0.50 {
                    let moon_rim = ((n.y - 0.50) / 0.50).powf(1.25) * 0.46;
                    col = col.lerp(Rgb::new(214.0, 232.0, 255.0), moon_rim);
                    lum = (lum + moon_rim * 0.28).clamp(0.0, 1.0);
                }
                self.plot_3d(pos, lum, col, 210, 1);
            }
        }

        // D. Plump velvety grey tucked front paws (British Shorthair chunky round paws!)
        let paws = [
            (Vec3::new(-0.34, -0.095, 0.245), 0.072, 0.046, 0.062, 212u16),
            (Vec3::new(-0.18, -0.105, 0.260), 0.070, 0.044, 0.060, 213u16),
        ];
        for &(pc, prx, pry, prz, pid) in &paws {
            for iv in 0..=12 {
                let phi = -PI * 0.45 + (iv as f32 / 12.0) * PI * 0.90;
                let (sp, cp) = phi.sin_cos();
                for iu in 0..=18 {
                    let ang = -PI * 0.55 + (iu as f32 / 18.0) * PI * 1.10;
                    let (sa, ca) = ang.sin_cos();
                    let pos = Vec3::new(pc.x + prx * cp * sa, pc.y + pry * sp, pc.z + prz * cp * ca);
                    let n = Vec3::new(sa * cp, sp, ca * cp).normalize();
                    let (lum, col) = shade_dual_light(
                        n,
                        pos,
                        &PAL_BSH_PLUSH,
                        0.92,
                        0.36,
                        lamp_power,
                        warm_light,
                        cool_light,
                    );
                    self.plot_3d(pos, lum, col, pid, 1);
                }
            }
        }

        // E. Iconic British Shorthair Broad Round Moon-Face + Chubby Cheeks + Copper Eyes!
        let head_center = Vec3::new(-0.30, 0.175 + breath * 0.4 + head_lift, 0.245);
        let head_pitch = 0.05 - alert * 0.10;
        let head_rot = Mat3::from_ypr(head_turn, head_pitch, 0.04 * (1.0 - alert));

        let hrx = 0.174; // Broad teddy-bear cheeks!
        let hry = 0.146;
        let hrz = 0.146;

        for iv in 0..=26 {
            let phi = -PI * 0.48 + (iv as f32 / 26.0) * PI * 0.96;
            let (sp, cp) = phi.sin_cos();
            for iu in 0..=34 {
                let ang = -PI * 0.58 + (iu as f32 / 34.0) * PI * 1.16;
                let (sa, ca) = ang.sin_cos();
                // Signature British Shorthair chubby jowls / lower cheek pads!
                let cheek_jowl = if sp < 0.08 && sp > -0.62 {
                    let side_bulge = (1.0 - (sa.abs() - 0.52).abs() * 2.1).clamp(0.0, 1.0);
                    let vert_bulge = (1.0 - ((sp + 0.24) * 2.6).abs()).clamp(0.0, 1.0);
                    side_bulge * vert_bulge
                } else {
                    0.0
                };
                let muzzle_pad = if sp < -0.02 && sp > -0.48 && ca > 0.65 && sa.abs() < 0.46 {
                    0.018 * (1.0 - (sa.abs() - 0.20).abs() * 2.5).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let p_loc = Vec3::new(
                    (hrx + cheek_jowl * 0.022) * cp * sa,
                    hry * sp - cheek_jowl * 0.008,
                    (hrz + muzzle_pad + cheek_jowl * 0.012) * cp * ca,
                );
                let n_loc = Vec3::new(sa * cp / hrx, sp / hry, ca * cp / hrz).normalize();

                let p_world = head_rot.mul_vec(p_loc).add(head_center);
                let n_world = head_rot.mul_vec(n_loc).normalize();

                // Soft paler silver-grey plush muzzle & chubby cheek highlights, solid blue-grey crown
                let is_plush_muzzle = sp < -0.04 && ca > 0.68 && sa.abs() < 0.56;
                let pal = if is_plush_muzzle {
                    &PAL_BSH_PLUSH
                } else {
                    &PAL_BSH_COAT
                };

                let (lum, col) = shade_dual_light(
                    n_world,
                    p_world,
                    pal,
                    0.96,
                    0.42,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(p_world, lum, col, 215, 1);
            }
        }

        // Neat, wider-spaced British Shorthair ears with softly rounded tips!
        let twitch_cycle = (t * 0.24).fract();
        let ear_twitch = if twitch_cycle > 0.88 && alert < 0.3 {
            ((twitch_cycle - 0.88) / 0.12 * PI * 2.0).sin() * 0.16
        } else {
            0.0
        };

        for side in [-1.0_f32, 1.0_f32] {
            let perk = 0.06 * alert;
            let ear_tilt = side * (0.30 - perk) + if side > 0.0 { ear_twitch } else { 0.0 };
            let ear_base = Vec3::new(side * 0.108, 0.104, 0.006);
            let ear_id = if side < 0.0 { 218 } else { 219 };

            for iv in 0..=16 {
                let v = iv as f32 / 16.0;
                // Softly rounded British Shorthair ear tip profile (wider & rounder than pointy ears)
                let w = 0.056 * (1.0 - v * v * 0.78);
                let h = 0.108 * v;
                let (st, ct) = ear_tilt.sin_cos();
                for iu in -8..=8 {
                    let u = iu as f32 / 8.0;
                    let ex = ear_base.x + h * st + u * w * ct;
                    let ey = ear_base.y + h * ct - u * w * st;
                    let ez = ear_base.z + 0.015 * (1.0 - u.abs());
                    let p_world = head_rot.mul_vec(Vec3::new(ex, ey, ez)).add(head_center);
                    let is_inner = u.abs() < 0.48 && v > 0.14 && v < 0.74;
                    let pal = if is_inner { &PAL_BSH_EAR_INNER } else { &PAL_BSH_COAT };
                    let n_world = head_rot.mul_vec(Vec3::new(u * 0.4, 0.25, 0.88).normalize()).normalize();
                    let (lum, col) = shade_dual_light(
                        n_world,
                        p_world,
                        pal,
                        if is_inner { 0.84 } else { 0.96 },
                        0.32,
                        lamp_power,
                        warm_light,
                        cool_light,
                    );
                    self.plot_3d(p_world, lum, col, ear_id, 1);
                }
            }
        }

        // Cute dark blue-slate British Shorthair nose leather & crisp silvery-white whiskers!
        for dy in -1..=1 {
            for dx in -2..=2 {
                let p_loc = Vec3::new(dx as f32 * 0.008, -0.022 + dy as f32 * 0.006, hrz + 0.018);
                let p_world = head_rot.mul_vec(p_loc).add(head_center);
                self.plot_3d_glyph(p_world, 0.38, Rgb::new(76.0, 82.0, 96.0), 220, 3, b'#');
            }
        }
        for side in [-1.0_f32, 1.0_f32] {
            for w_idx in 0..3 {
                let angle = (w_idx as f32 - 1.0) * 0.16;
                for s in 1..=9 {
                    let f = s as f32 / 9.0;
                    let p_loc = Vec3::new(
                        side * (0.056 + f * 0.115),
                        -0.024 + f * angle * 0.12 - f * f * 0.014,
                        hrz + 0.012 - f * 0.015,
                    );
                    let p_world = head_rot.mul_vec(p_loc).add(head_center);
                    self.plot_3d_glyph(
                        p_world,
                        0.72 * (1.0 - f * 0.32),
                        Rgb::new(236.0, 240.0, 248.0),
                        221,
                        3,
                        if w_idx == 1 { b'=' } else { b':' },
                    );
                }
            }
        }

        // Signature British Shorthair BIG ROUND COPPER-AMBER EYES!
        // Cozy closed slate arcs while dozing -> huge glowing copper-gold round eyes tracking the rat!
        let slow_blink = ((t * 0.22).fract() > 0.93) as i32;
        let eye_open = if slow_blink == 1 && alert < 0.2 { 0.0 } else { alert };
        let pupil_shift = ((look_target_x - head_center.x) * 0.014).clamp(-0.012, 0.012);

        for side in [-1.0_f32, 1.0_f32] {
            let ex = side * 0.064;
            let ey = 0.026;
            if eye_open < 0.28 {
                for k in -4..=4 {
                    let u = k as f32 / 4.0;
                    let p_loc = Vec3::new(ex + u * 0.026, ey - 0.009 * (1.0 - u * u), hrz + 0.018);
                    let p_world = head_rot.mul_vec(p_loc).add(head_center);
                    self.plot_3d_glyph(p_world, 0.34, Rgb::new(48.0, 54.0, 66.0), 224, 3, b'=');
                }
            } else {
                // Big round glowing copper-amber British Shorthair eyes!
                let open_h = 0.029 * eye_open;
                for iy in -4..=4 {
                    let vy = iy as f32 / 4.0;
                    for ix in -4..=4 {
                        let vx = ix as f32 / 4.0;
                        if vx * vx + vy * vy > 1.0 {
                            continue;
                        }
                        let p_loc = Vec3::new(ex + vx * 0.028, ey + vy * open_h, hrz + 0.020);
                        let p_world = head_rot.mul_vec(p_loc).add(head_center);
                        let px_rel = vx * 0.028 - pupil_shift;
                        let is_pupil = px_rel.abs() < 0.009 && vy.abs() < 0.76;
                        let is_glint = ix == -2 && iy == 2;
                        if is_glint {
                            self.plot_3d_glyph(p_world, 1.0, Rgb::new(255.0, 255.0, 255.0), 226, 3, b'@');
                        } else if is_pupil {
                            self.plot_3d_glyph(p_world, 0.14, Rgb::new(18.0, 16.0, 18.0), 225, 3, b';');
                        } else {
                            // Deep rich British Shorthair copper-gold iris
                            let iris_col = Rgb::new(255.0, 164.0, 34.0).lerp(Rgb::new(255.0, 214.0, 86.0), 0.45 + 0.35 * vy);
                            self.plot_3d_glyph(p_world, 0.94, iris_col, 225, 3, b'@');
                        }
                    }
                }
            }
        }

        // F. Thick, plush, blunt-tipped solid grey British Shorthair tail draped over the windowsill!
        let tail_freq = 1.45 + alert * 2.1;
        let tail_amp = 0.056 + alert * 0.040;
        let tp0 = Vec3::new(0.24, -0.05, 0.18);
        let tp1 = Vec3::new(0.35 + (t * tail_freq).sin() * tail_amp * 0.35, -0.17, 0.28);
        let tp2 = Vec3::new(0.32 + (t * tail_freq - 0.9).sin() * tail_amp * 0.85, -0.36, 0.30);
        let tp3 = Vec3::new(
            0.22 + (t * tail_freq - 1.8).sin() * tail_amp * 1.25,
            -0.46 + (t * tail_freq - 1.4).cos() * 0.025,
            0.31,
        );

        let t_steps = 44usize;
        for iv in 0..=t_steps {
            let v = iv as f32 / t_steps as f32;
            let c = bezier3(tp0, tp1, tp2, tp3, v);
            let tan = bezier3_tangent(tp0, tp1, tp2, tp3, v).normalize();
            let side = tan.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
            let fwd = side.cross(tan).normalize();
            // Thick plush otter-tail with blunt rounded tip
            let r_tail = 0.044 * (1.0 - 0.12 * v + 0.14 * (v * PI).sin());
            let faint_band = (v * 16.0).sin() > 0.65;
            let pal = if faint_band { &PAL_BSH_DEEP } else { &PAL_BSH_COAT };

            for iu in 0..12 {
                let ang = (iu as f32 / 12.0) * PI * 2.0;
                let (sa, ca) = ang.sin_cos();
                let n = side.scale(ca).add(fwd.scale(sa)).normalize();
                if n.z < -0.2 {
                    continue;
                }
                let pos = c.add(n.scale(r_tail));
                let (lum, col) = shade_dual_light(n, pos, pal, 0.92, 0.34, lamp_power, warm_light, cool_light);
                self.plot_3d(pos, lum, col, 228, 1);
            }
        }
    }

    /// Detailed pastel flowers (peony, 2 tulips, white freesia sprig & leaves) in a ceramic vase right next to the cat!
    fn render_flowers_in_vase(&mut self, lamp_power: f32, warm_light: Vec3, cool_light: Vec3) {
        let vx = 0.56;
        let vy = -0.17;
        let vz = 0.15;
        let t = self.time;
        let sway = (t * 0.95).sin() * 0.018 + self.wind_push * 0.08;

        // A. Ribbed pastel-celadon ceramic vase (3D lathe)
        for iv in 0..=26 {
            let v = iv as f32 / 26.0;
            let y = vy + v * 0.25;
            // Classic amphora vase silhouette: rounded belly, slender neck, gently flared rim
            let r = 0.068
                + 0.048 * (v * PI * 1.15).sin().max(0.0)
                - 0.042 * (-(v - 0.80).powi(2) * 38.0).exp()
                + 0.018 * v.powf(6.0);
            for iu in 0..=28 {
                let ang = -PI * 0.56 + (iu as f32 / 28.0) * PI * 1.12;
                let (sa, ca) = ang.sin_cos();
                let flute = 1.0 + 0.03 * (ang * 10.0).cos();
                let pos = Vec3::new(vx + r * flute * sa, y, vz + r * flute * ca);
                let n = Vec3::new(sa, 0.14 * (0.5 - v), ca).normalize();
                let (lum, col) = shade_dual_light(
                    n,
                    pos,
                    &PAL_VASE,
                    0.88 + 0.14 * v,
                    1.05,
                    lamp_power,
                    warm_light,
                    cool_light,
                );
                self.plot_3d(pos, lum, col, 300, 1);
            }
        }

        let neck = Vec3::new(vx, vy + 0.23, vz);

        // B. 4 Arching Emerald-Sage Leaves draping gracefully from the vase
        let leaves: [(Vec3, Vec3, Vec3, f32, u16); 4] = [
            (
                neck.add(Vec3::new(-0.08, 0.08, 0.01)),
                neck.add(Vec3::new(-0.20, 0.11, 0.03)),
                neck.add(Vec3::new(-0.27, 0.04, 0.02)),
                0.044,
                310,
            ),
            (
                neck.add(Vec3::new(0.08, 0.08, 0.01)),
                neck.add(Vec3::new(0.22, 0.13, 0.03)),
                neck.add(Vec3::new(0.30, 0.06, 0.02)),
                0.046,
                311,
            ),
            (
                neck.add(Vec3::new(-0.04, 0.12, -0.02)),
                neck.add(Vec3::new(-0.10, 0.24, -0.03)),
                neck.add(Vec3::new(-0.14, 0.34, -0.04)),
                0.034,
                312,
            ),
            (
                neck.add(Vec3::new(0.06, 0.12, -0.02)),
                neck.add(Vec3::new(0.14, 0.25, -0.02)),
                neck.add(Vec3::new(0.20, 0.35, -0.04)),
                0.034,
                313,
            ),
        ];

        for &(p1, p2, p3, max_w, lid) in &leaves {
            let p3s = p3.add(Vec3::new(sway * 1.1, 0.0, 0.0));
            let p2s = p2.add(Vec3::new(sway * 0.6, 0.0, 0.0));
            for iv in 0..=26 {
                let v = iv as f32 / 26.0;
                let c = bezier3(neck, p1, p2s, p3s, v);
                let tan = bezier3_tangent(neck, p1, p2s, p3s, v).normalize();
                let side = tan.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
                let up = side.cross(tan).normalize();
                let hw = max_w * (v.max(1e-3).powf(0.45) * (1.0 - v).max(1e-3).powf(0.75) * 2.25).clamp(0.0, 1.0);
                for iu in -5..=5 {
                    let u = iu as f32 / 5.0;
                    let pos = c.add(side.scale(u * hw)).add(up.scale(-0.010 * (1.0 - u.abs())));
                    let n = up.add(side.scale(if u >= 0.0 { 0.4 } else { -0.4 })).normalize();
                    let (lum, col) = shade_dual_light(
                        if n.z < 0.0 { n.scale(-1.0) } else { n },
                        pos,
                        &PAL_LEAF,
                        0.72 + 0.28 * v,
                        0.45,
                        lamp_power,
                        warm_light,
                        cool_light,
                    );
                    self.plot_3d(pos, lum, col, lid, 1);
                }
            }
        }

        // C. Two Sculptural Mini Tulips (peach-coral leaning left, butter-gold leaning right)
        self.render_vase_tulip(
            neck,
            Vec3::new(vx - 0.14 + sway, vy + 0.44, vz + 0.01),
            0.34,
            0.12,
            0.105,
            0.235,
            &PAL_FLOWER_PEACH,
            320,
            lamp_power,
            warm_light,
            cool_light,
        );
        self.render_vase_tulip(
            neck,
            Vec3::new(vx + 0.13 + sway * 1.1, vy + 0.43, vz + 0.00),
            -0.32,
            0.12,
            0.102,
            0.228,
            &PAL_FLOWER_GOLD,
            340,
            lamp_power,
            warm_light,
            cool_light,
        );

        // D. Lush Ruffled Pastel Blush-Rose Peony nestled in the heart of the vase
        let peony_pos = Vec3::new(vx + 0.01 + sway * 0.7, vy + 0.34, vz + 0.07);
        self.render_vase_peony(peony_pos, 0.148, &PAL_FLOWER_ROSE, 360, lamp_power, warm_light, cool_light);

        // E. Delicate Arching White Star-Blossom Sprig rising high on the right
        let sp0 = neck;
        let sp1 = Vec3::new(vx + 0.05, vy + 0.44, vz - 0.02);
        let sp2 = Vec3::new(vx + 0.16 + sway * 0.9, vy + 0.58, vz - 0.01);
        let sp3 = Vec3::new(vx + 0.30 + sway * 1.4, vy + 0.64, vz + 0.01);
        for iv in 0..=28 {
            let v = iv as f32 / 28.0;
            let pos = bezier3(sp0, sp1, sp2, sp3, v);
            self.plot_3d(pos, 0.50, Rgb::new(62.0, 178.0, 102.0), 390, 1);
        }
        for (idx, &s) in [0.56_f32, 0.72, 0.86, 0.98].iter().enumerate() {
            let c = bezier3(sp0, sp1, sp2, sp3, s).add(Vec3::new(0.0, 0.012, 0.02));
            let r = 0.044 - idx as f32 * 0.007;
            for k in 0..5 {
                let a = (k as f32) * (PI * 2.0 / 5.0) + 0.2;
                let (sa, ca) = a.sin_cos();
                for j in 1..=5 {
                    let f = j as f32 / 5.0;
                    let pos = c.add(Vec3::new(sa * r * f, ca * r * f, 0.015 * (1.0 - f * 0.5)));
                    let lum = 0.72 + 0.26 * (1.0 - f * 0.4);
                    let col = Rgb::new(238.0, 240.0, 250.0).lerp(Rgb::new(255.0, 255.0, 255.0), 1.0 - f);
                    self.plot_3d(pos, lum, col, 392 + idx as u16, 1);
                }
            }
            // Tiny golden throat dot
            self.plot_3d(c.add(Vec3::new(0.0, 0.0, 0.02)), 0.92, Rgb::new(255.0, 224.0, 114.0), 398, 1);
        }
    }

    fn render_vase_tulip(
        &mut self,
        base: Vec3,
        head: Vec3,
        roll: f32,
        pitch: f32,
        radius: f32,
        height: f32,
        palette: &Palette,
        id_base: u16,
        lamp_power: f32,
        warm_light: Vec3,
        cool_light: Vec3,
    ) {
        let p1 = Vec3::new(base.x * 0.7 + head.x * 0.3, base.y * 0.5 + head.y * 0.5, base.z);
        let p2 = Vec3::new(base.x * 0.25 + head.x * 0.75, base.y * 0.2 + head.y * 0.8, head.z);
        for iv in 0..=24 {
            let v = iv as f32 / 24.0;
            let c = bezier3(base, p1, p2, head, v);
            for dx in -1..=1 {
                let pos = c.add(Vec3::new(dx as f32 * 0.008, 0.0, 0.008));
                self.plot_3d(pos, 0.54 + 0.16 * v, Rgb::new(58.0, 182.0, 102.0), id_base, 1);
            }
        }

        let rot = Mat3::from_ypr(0.0, pitch, roll);
        let petals: [(f32, bool, u16); 6] = [
            (0.0, true, id_base + 1),
            (1.96, true, id_base + 2),
            (-1.96, true, id_base + 3),
            (0.98, false, id_base + 4),
            (-0.98, false, id_base + 5),
            (PI, false, id_base + 6),
        ];

        for &(azim, is_outer, pid) in &petals {
            for iv in 0..=22 {
                let v = iv as f32 / 22.0;
                let w_env = (v.max(1e-3).powf(0.42) * (1.0 - v).max(1e-3).powf(0.65) * 2.25).clamp(0.0, 1.0);
                let half_ang = (if is_outer { 0.72 } else { 0.68 }) * w_env;
                let belly = (v * PI * 0.88).sin().max(0.0).powf(0.56);
                let base_r = radius * (0.12 + 0.78 * belly + if is_outer { 0.22 } else { 0.09 } * v * v)
                    + if is_outer { 0.012 } else { -0.008 };
                let y = height * (if is_outer { 0.90 } else { 1.10 }) * v.powf(0.86);

                for iu in 0..=16 {
                    let u = -1.0 + 2.0 * (iu as f32 / 16.0);
                    let ang = azim + u * half_ang;
                    let r = base_r + (1.0 - u * u) * radius * 0.06 * (v * PI).sin();
                    let (sa, ca) = ang.sin_cos();
                    let p_world = rot.mul_vec(Vec3::new(r * sa, y, r * ca)).add(head);
                    let mut n_world = rot.mul_vec(Vec3::new(sa * 0.85, 0.22, ca * 0.85).normalize()).normalize();
                    let mut inside = 1.0;
                    if n_world.z < 0.0 {
                        n_world = n_world.scale(-1.0);
                        inside = 0.62;
                    }
                    let ao = (0.74 + 0.26 * v) * inside * (1.0 - 0.20 * u * u);
                    let (lum, col) = shade_dual_light(n_world, p_world, palette, ao, 0.85, lamp_power, warm_light, cool_light);
                    self.plot_3d(p_world, lum, col, pid, 1);
                }
            }
        }
    }

    fn render_vase_peony(
        &mut self,
        center: Vec3,
        r_scale: f32,
        palette: &Palette,
        id_base: u16,
        lamp_power: f32,
        warm_light: Vec3,
        cool_light: Vec3,
    ) {
        let rot = Mat3::from_ypr(-0.14, 1.04, -0.08);
        let rings: [(usize, f32, f32, f32, f32, f32); 4] = [
            (7, 1.24, 1.04, 0.00, 0.14, 0.92),
            (7, 0.92, 0.84, 0.07, 0.56, 1.02),
            (6, 0.60, 0.62, 0.13, 0.28, 1.08),
            (5, 0.30, 0.40, 0.18, 0.72, 1.14),
        ];
        let mut pid = id_base + 1;
        for (ri, &(count, tilt, span_m, y_off, phase, ring_ao)) in rings.iter().enumerate() {
            let (st, ct) = tilt.sin_cos();
            let span = r_scale * span_m;
            for k in 0..count {
                let azim = phase + (k as f32 / count as f32) * PI * 2.0;
                let (saz, caz) = azim.sin_cos();
                let dome_n = Vec3::new(saz * 0.45, 0.76, caz * 0.45).normalize();
                let cur_id = pid;
                pid += 1;

                for iv in 0..=14 {
                    let v = iv as f32 / 14.0;
                    let w_env = (v.max(1e-3).powf(0.36) * (1.0 - 0.78 * v).max(0.08).powf(0.28) * 1.38).clamp(0.0, 1.0);
                    let base_r = r_scale * 0.08 + span * (v * PI * 0.62).sin() * st;
                    let y0 = r_scale * y_off + span * (v * ct + 0.16 * (v * PI).sin()) + span * 0.22 * v * v * (1.0 - st * 0.4);
                    for iu in 0..=12 {
                        let u = -1.0 + 2.0 * (iu as f32 / 12.0);
                        let ang = azim + u * 0.56 * w_env;
                        let wave = (u * PI * 2.5 + k as f32 * 1.5 + ri as f32).sin() * 0.014 * v * v;
                        let (sa, ca) = ang.sin_cos();
                        let r = base_r + (1.0 - u * u) * 0.025 * r_scale;
                        let p_world = rot.mul_vec(Vec3::new(r * sa, y0 + wave, r * ca)).add(center);
                        let mut n_world = rot.mul_vec(dome_n).normalize();
                        if n_world.z < 0.0 {
                            n_world = n_world.scale(-1.0);
                        }
                        let lip = if v > 0.70 { 1.0 + (v - 0.70) * 0.85 } else { 1.0 };
                        let ao = (0.52 + 0.58 * v) * ring_ao * lip;
                        let (lum, col) = shade_dual_light(n_world, p_world, palette, ao, 0.95, lamp_power, warm_light, cool_light);
                        self.plot_3d(p_world, lum, col, cur_id, 1);
                    }
                }
            }
        }
        // Golden peony heart
        for k in 0..8 {
            let a = (k as f32 / 8.0) * PI * 2.0;
            let (sa, ca) = a.sin_cos();
            let p_world = rot.mul_vec(Vec3::new(r_scale * 0.14 * sa, r_scale * 0.20, r_scale * 0.14 * ca)).add(center);
            self.plot_3d(p_world, 0.92, Rgb::new(255.0, 224.0, 114.0), id_base + 50, 1);
        }
    }

    /// Detailed animated curious little rat running in, sitting up to think (`?` -> `!`), and scurrying out!
    fn render_rat(&mut self, lamp_power: f32, warm_light: Vec3, cool_light: Vec3) {
        let rx = self.rat.x;
        let dir = self.rat.dir; // +1 right, -1 left
        let sit = self.rat.sit_amt;
        let hop = self.rat.hop_y;
        let stride = self.rat.stride;
        let t = self.time;

        let ground_y = -0.71 + hop;
        let rz = 0.38;

        // Body posture: low stretched runner (sit=0) -> plump pear-shaped upright thinker (sit=1)!
        let body_tilt = dir * (sit * 0.42);
        let body_center = Vec3::new(rx, ground_y + 0.056 + sit * 0.036, rz);
        let body_rot = Mat3::from_ypr(0.0, 0.0, body_tilt);

        // A. Plump pear-shaped furry rat body
        let brx = 0.125 - sit * 0.028;
        let bry = 0.068 + sit * 0.022;
        let brz = 0.068;
        for iv in 0..=18 {
            let phi = -PI * 0.46 + (iv as f32 / 18.0) * PI * 0.92;
            let (sp, cp) = phi.sin_cos();
            for iu in 0..=26 {
                let ang = -PI * 0.58 + (iu as f32 / 26.0) * PI * 1.16;
                let (sa, ca) = ang.sin_cos();
                let taper = 1.0 - 0.18 * (sa * dir);
                let p_loc = Vec3::new(brx * cp * sa, bry * taper * sp, brz * taper * cp * ca);
                let n_loc = Vec3::new(sa * cp / brx, sp / bry, ca * cp / brz).normalize();
                let p_world = body_rot.mul_vec(p_loc).add(body_center);
                let n_world = body_rot.mul_vec(n_loc).normalize();
                let pal = if sp < -0.30 { &PAL_RAT_BELLY } else { &PAL_RAT_FUR };
                let (lum, col) = shade_dual_light(n_world, p_world, pal, 0.95, 0.45, lamp_power, warm_light, cool_light);
                self.plot_3d(p_world, lum, col, 410, 1);
            }
        }

        // B. Distinct pointed rat head perched cleanly forward/up + twitching pink nose + whiskers!
        let nose_twitch = (t * 14.0).sin() * 0.005 * (0.3 + 0.7 * sit);
        let head_center = body_center.add(Vec3::new(dir * (0.118 - sit * 0.052), 0.024 + sit * 0.088, 0.018));
        let head_tilt = dir * (sit * 0.22);
        let head_rot = Mat3::from_ypr(0.0, 0.0, head_tilt);

        for iv in 0..=16 {
            let phi = -PI * 0.46 + (iv as f32 / 16.0) * PI * 0.92;
            let (sp, cp) = phi.sin_cos();
            for iu in 0..=22 {
                let ang = -PI * 0.58 + (iu as f32 / 22.0) * PI * 1.16;
                let (sa, ca) = ang.sin_cos();
                let forward = (sa * dir).max(0.0);
                let snout_taper = 1.0 - 0.54 * forward;
                let p_loc = Vec3::new(0.088 * cp * sa, 0.048 * snout_taper * sp + nose_twitch * forward, 0.048 * snout_taper * cp * ca);
                let n_loc = Vec3::new(sa * cp, sp, ca * cp).normalize();
                let p_world = head_rot.mul_vec(p_loc).add(head_center);
                let n_world = head_rot.mul_vec(n_loc).normalize();
                let (lum, col) = shade_dual_light(n_world, p_world, &PAL_RAT_FUR, 0.98, 0.52, lamp_power, warm_light, cool_light);
                self.plot_3d(p_world, lum, col, 412, 1);
            }
        }

        // Twitching bright pink rat nose tip + cute delicate rat whiskers
        let nose_pos = head_rot
            .mul_vec(Vec3::new(dir * 0.090, -0.002 + nose_twitch, 0.024))
            .add(head_center);
        self.plot_3d_glyph(nose_pos, 0.96, Rgb::new(255.0, 154.0, 178.0), 413, 3, b'@');
        for wy in [-0.014_f32, 0.012] {
            for s in 1..=4 {
                let f = s as f32 / 4.0;
                let wp = nose_pos.add(Vec3::new(dir * f * 0.042, wy * f, 0.005));
                self.plot_3d_glyph(wp, 0.58, Rgb::new(220.0, 214.0, 212.0), 413, 3, b':');
            }
        }

        // Bright curious beady rat eye
        let eye_pos = head_rot
            .mul_vec(Vec3::new(dir * 0.032, 0.020, 0.048))
            .add(head_center);
        self.plot_3d_glyph(eye_pos, 1.0, Rgb::new(255.0, 250.0, 224.0), 414, 3, b'*');

        // Two distinct rounded pink-lined rat ears sticking proudly above the head!
        for &(ex_off, ey_off, ez_off, eid) in &[(-0.016_f32, 0.062_f32, 0.030_f32, 415u16), (-0.052, 0.056, -0.010, 416)] {
            let ec = head_rot
                .mul_vec(Vec3::new(dir * ex_off, ey_off, ez_off))
                .add(head_center);
            for iy in -5..=5 {
                for ix in -5..=5 {
                    let fx = ix as f32 / 5.0;
                    let fy = iy as f32 / 5.0;
                    if fx * fx + fy * fy > 1.0 {
                        continue;
                    }
                    let pos = ec.add(Vec3::new(fx * 0.034, fy * 0.034, 0.010));
                    let is_inner = fx * fx + fy * fy < 0.48;
                    let pal = if is_inner { &PAL_PINK_ACCENT } else { &PAL_RAT_FUR };
                    let col = pal.sample(0.76 + 0.16 * fy, 0.2, 0.1);
                    self.plot_3d(pos, 0.84, col, eid, 1);
                }
            }
        }

        // C. Animated scurrying pink paws
        let is_running = matches!(self.rat.phase, RatPhase::ScurryIn | RatPhase::ScurryOut);
        let front_paw_cycle = if is_running { stride.sin() * 0.038 } else { 0.0 };
        let back_paw_cycle = if is_running { (stride + PI).sin() * 0.040 } else { 0.0 };

        let paws = [
            Vec3::new(
                rx + dir * (0.068 - sit * 0.012) + front_paw_cycle,
                ground_y + 0.010 + sit * 0.064 + front_paw_cycle.max(0.0) * 0.5,
                rz + 0.034,
            ),
            Vec3::new(
                rx - dir * 0.055 + back_paw_cycle,
                ground_y + 0.008 + back_paw_cycle.max(0.0) * 0.45,
                rz + 0.034,
            ),
        ];
        for (i, &pp) in paws.iter().enumerate() {
            for dx in -2..=2 {
                self.plot_3d(
                    pp.add(Vec3::new(dx as f32 * 0.008, 0.0, 0.0)),
                    0.82,
                    Rgb::new(248.0, 166.0, 182.0),
                    418 + i as u16,
                    1,
                );
            }
        }

        // D. Long curvy expressive pink rat tail streaming gracefully behind
        let tail_wave = if is_running {
            (stride * 0.7).sin() * 0.034
        } else {
            (t * 2.4).sin() * 0.024
        };
        let tp0 = body_center.add(Vec3::new(-dir * 0.095, -0.035 - sit * 0.020, 0.0));
        let tp1 = Vec3::new(rx - dir * 0.22, ground_y + 0.016 + tail_wave * 0.5, rz - 0.01);
        let tp2 = Vec3::new(rx - dir * 0.33, ground_y + 0.036 - tail_wave, rz - 0.01);
        let tp3 = Vec3::new(rx - dir * 0.42, ground_y + 0.064 + tail_wave * 1.1, rz);
        for i in 0..=30 {
            let v = i as f32 / 30.0;
            let c = bezier3(tp0, tp1, tp2, tp3, v);
            let col = PAL_PINK_ACCENT.sample(0.72 - 0.16 * v, 0.2, 0.1);
            self.plot_3d(c, 0.74 - 0.20 * v, col, 420, 1);
            if v < 0.60 {
                self.plot_3d(c.add(Vec3::new(0.0, 0.008, 0.004)), 0.80, col, 420, 1);
            }
        }

        // E. Crisp Floating ASCII Thought Bubble (`?` when thinking, `!` when startled!)
        // Positioned cleanly in the open dark space beside/above the rat's head so it never overlaps the sill!
        if matches!(self.rat.phase, RatPhase::Think | RatPhase::Startled) {
            let is_startled = self.rat.phase == RatPhase::Startled;
            let bubble_pop = if is_startled {
                1.0
            } else {
                ease_out_cubic(((3.2 - self.rat.timer) / 0.55).clamp(0.0, 1.0))
            };
            let bob = (t * 3.2).sin() * 0.010;
            let anchor = head_center.add(Vec3::new(dir * 0.12, 0.055, 0.08));

            if bubble_pop > 0.20 {
                self.plot_3d_glyph(
                    anchor.add(Vec3::new(0.0, 0.015, 0.0)),
                    0.82,
                    Rgb::new(226.0, 234.0, 248.0),
                    430,
                    3,
                    b'.',
                );
            }
            if bubble_pop > 0.45 {
                self.plot_3d_glyph(
                    anchor.add(Vec3::new(dir * 0.045, 0.055, 0.0)),
                    0.88,
                    Rgb::new(238.0, 244.0, 255.0),
                    431,
                    3,
                    b':',
                );
            }

            if bubble_pop > 0.65 {
                let cloud_c = anchor.add(Vec3::new(dir * 0.12, 0.120 + bob, 0.02));
                let crx = 0.092 * bubble_pop;
                let cry = 0.058 * bubble_pop;
                for k in 0..28 {
                    let a = (k as f32 / 28.0) * PI * 2.0;
                    let (sa, ca) = a.sin_cos();
                    let puff = 1.0 + 0.14 * (a * 5.0).sin().abs();
                    let pos = cloud_c.add(Vec3::new(crx * puff * ca, cry * puff * sa, 0.0));
                    let col = if is_startled {
                        Rgb::new(255.0, 214.0, 146.0)
                    } else {
                        Rgb::new(224.0, 234.0, 250.0)
                    };
                    self.plot_3d_glyph(pos, 0.80, col, 432, 3, if k % 2 == 0 { b'+' } else { b'*' });
                }

                let pulse = 0.88 + 0.12 * (t * 6.0).sin();
                let icon = if is_startled { b'!' } else { b'?' };
                let icon_col = if is_startled {
                    Rgb::new(255.0, 122.0, 88.0)
                } else {
                    Rgb::new(255.0, 228.0, 112.0).scale(pulse)
                };
                self.plot_3d_glyph(cloud_c.add(Vec3::new(0.0, 0.0, 0.03)), 1.0, icon_col, 435, 3, icon);
            }
        }
    }

    #[inline]
    fn plot_3d(&mut self, world: Vec3, lum: f32, col: Rgb, surface_id: u16, kind: u8) {
        self.plot_3d_glyph(world, lum, col, surface_id, kind, 0);
    }

    #[inline]
    fn plot_3d_glyph(
        &mut self,
        world: Vec3,
        lum: f32,
        col: Rgb,
        surface_id: u16,
        kind: u8,
        forced_glyph: u8,
    ) {
        let cam_z = 3.80;
        let dz = cam_z - world.z;
        if dz < 0.4 {
            return;
        }
        let persp = cam_z / dz;

        let sw = (self.cols * 2) as f32;
        let sh = (self.rows * 2) as f32;

        // Aspect-aware fit for BOTH widescreen desktop AND narrow portrait phones with zero clipping
        let scale_y_by_h = sh * 0.455;
        let max_scale_x = (sw * 0.45) / 1.32;
        let scale_y_by_w = max_scale_x * self.char_aspect;
        let scale_y = scale_y_by_h.min(scale_y_by_w);
        let scale_x = scale_y / self.char_aspect;

        let is_portrait = scale_y_by_w < scale_y_by_h * 0.92;
        let center_y_ratio = if is_portrait { 0.495 } else { 0.505 };

        let sx = (sw * 0.5 + world.x * persp * scale_x) as i32;
        let sy = (sh * center_y_ratio - world.y * persp * scale_y) as i32;
        let sw_i = (self.cols * 2) as i32;
        let sh_i = (self.rows * 2) as i32;

        if sx < 0 || sy < 0 || sx >= sw_i || sy >= sh_i {
            return;
        }

        let idx = (sy as usize) * (self.cols * 2) + (sx as usize);
        if world.z > self.sub_buf[idx].z {
            let (r, g, b) = col.to_u8();
            self.sub_buf[idx] = SubPixel {
                z: world.z,
                lum: lum.clamp(0.0, 1.0),
                r,
                g,
                b,
                surface_id,
                kind,
                forced_glyph,
            };
        }
    }

    fn resolve_grid(&mut self) {
        let cols = self.cols;
        let rows = self.rows;
        let sw = cols * 2;

        // 2×2 supersampled downsample onto regular ASCII grid
        for row in 0..rows {
            for col in 0..cols {
                let samples = [
                    self.sub_buf[(row * 2) * sw + (col * 2)],
                    self.sub_buf[(row * 2) * sw + (col * 2 + 1)],
                    self.sub_buf[(row * 2 + 1) * sw + (col * 2)],
                    self.sub_buf[(row * 2 + 1) * sw + (col * 2 + 1)],
                ];

                let mut best_z = -1e9_f32;
                let mut best_id = 0u16;
                let mut best_kind = 0u8;
                let mut best_forced = 0u8;
                let mut total_cov = 0u8;

                for s in &samples {
                    if s.kind != 0 {
                        total_cov += 1;
                        if s.z > best_z {
                            best_z = s.z;
                            best_id = s.surface_id;
                            best_kind = s.kind;
                            best_forced = s.forced_glyph;
                        }
                    }
                }

                let idx = row * cols + col;
                if total_cov == 0 {
                    self.cell_buf[idx] = CellSummary::EMPTY;
                    continue;
                }

                let mut lum_sum = 0.0_f32;
                let mut r_sum = 0.0_f32;
                let mut g_sum = 0.0_f32;
                let mut b_sum = 0.0_f32;
                let mut count = 0.0_f32;

                for s in &samples {
                    if s.kind != 0 && (s.surface_id == best_id || (best_z - s.z) < 0.035) {
                        lum_sum += s.lum;
                        r_sum += s.r as f32;
                        g_sum += s.g as f32;
                        b_sum += s.b as f32;
                        count += 1.0;
                    }
                }

                let inv = 1.0 / count.max(1.0);
                self.cell_buf[idx] = CellSummary {
                    z: best_z,
                    lum: lum_sum * inv,
                    r: r_sum * inv,
                    g: g_sum * inv,
                    b: b_sum * inv,
                    surface_id: best_id,
                    kind: best_kind,
                    coverage: total_cov,
                    forced_glyph: best_forced,
                };
            }
        }

        // Resolve final ASCII glyphs + depth-edge crease separation
        for row in 0..rows {
            for col in 0..cols {
                let idx = row * cols + col;
                let out_i = idx * 4;
                let cell = self.cell_buf[idx];

                if cell.kind == 0 {
                    self.out_buf[out_i] = b' ';
                    self.out_buf[out_i + 1] = 0;
                    self.out_buf[out_i + 2] = 0;
                    self.out_buf[out_i + 3] = 0;
                    continue;
                }

                if cell.forced_glyph != 0 {
                    self.out_buf[out_i] = cell.forced_glyph;
                    self.out_buf[out_i + 1] = cell.r.clamp(0.0, 255.0) as u8;
                    self.out_buf[out_i + 2] = cell.g.clamp(0.0, 255.0) as u8;
                    self.out_buf[out_i + 3] = cell.b.clamp(0.0, 255.0) as u8;
                    continue;
                }

                let mut lum = cell.lum;
                let mut r = cell.r;
                let mut g = cell.g;
                let mut b = cell.b;

                let mut occluded_by_front = false;
                let mut is_silhouette_edge = false;
                if cell.kind == 1 {
                    let neighbors: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                    for &(dx, dy) in &neighbors {
                        let nx = col as i32 + dx;
                        let ny = row as i32 + dy;
                        if nx < 0 || ny < 0 || nx >= cols as i32 || ny >= rows as i32 {
                            continue;
                        }
                        let nb = self.cell_buf[ny as usize * cols + nx as usize];
                        if nb.kind == 0 {
                            is_silhouette_edge = true;
                        } else if nb.kind == 1 && nb.surface_id != cell.surface_id && (nb.z - cell.z) > 0.028 {
                            occluded_by_front = true;
                        }
                    }
                }

                if occluded_by_front {
                    lum *= 0.64;
                    r *= 0.80;
                    g *= 0.80;
                    b *= 0.80;
                }

                if is_silhouette_edge && cell.coverage < 4 {
                    let edge_scale = match cell.coverage {
                        1 => 0.38,
                        2 => 0.60,
                        3 => 0.82,
                        _ => 1.0,
                    };
                    lum *= edge_scale;
                }

                let shaped_lum = lum.clamp(0.0, 1.0).powf(1.18);
                let ramp_f = shaped_lum.clamp(0.0, 0.999) * (DENSITY_RAMP.len() as f32);
                let ramp_idx = (ramp_f as usize).min(DENSITY_RAMP.len() - 1);

                self.out_buf[out_i] = DENSITY_RAMP[ramp_idx];
                self.out_buf[out_i + 1] = r.clamp(0.0, 255.0) as u8;
                self.out_buf[out_i + 2] = g.clamp(0.0, 255.0) as u8;
                self.out_buf[out_i + 3] = b.clamp(0.0, 255.0) as u8;
            }
        }

        // Minimalist white twinkling stars in the empty night void & upper snowy window sky
        let t = self.time;
        for star in &self.stars {
            let col = ((star.nx * cols as f32) as usize).min(cols - 1);
            let row = ((star.ny * rows as f32) as usize).min(rows - 1);
            let idx = row * cols + col;
            if self.cell_buf[idx].kind != 0 {
                continue;
            }
            let twinkle = 0.52 + 0.48 * (t * star.speed + star.phase).sin();
            let intensity = (star.base_lum * twinkle).clamp(0.18, 0.96);
            let out_i = idx * 4;
            self.out_buf[out_i] = b'.';
            self.out_buf[out_i + 1] = (intensity * 224.0) as u8;
            self.out_buf[out_i + 2] = (intensity * 234.0) as u8;
            self.out_buf[out_i + 3] = (intensity * 250.0) as u8;
        }
    }
}

/// Dual-light cozy interior shader: warm amber lamp from left + cool snowy moonlight from window!
#[inline]
fn shade_dual_light(
    normal: Vec3,
    world_pos: Vec3,
    palette: &Palette,
    ao: f32,
    spec_strength: f32,
    lamp_power: f32,
    warm_light: Vec3,
    cool_light: Vec3,
) -> (f32, Rgb) {
    let view = Vec3::new(0.0, 0.0, 1.0);

    // Distance attenuation from the cozy table lamp at (-0.96, 0.26, 0.08)
    let lamp_dir = Vec3::new(-0.96 - world_pos.x, 0.26 - world_pos.y, 0.22 - world_pos.z);
    let dist = lamp_dir.len();
    let lamp_att = (1.18 / (1.0 + dist * dist * 0.42)) * lamp_power;

    let ndl_warm = normal.dot(warm_light);
    let wrap_warm = ((ndl_warm + 0.40) / 1.40).clamp(0.0, 1.0);
    let warm_term = (0.55 * ndl_warm.max(0.0) + 0.45 * wrap_warm) * lamp_att;

    let cool_term = normal.dot(cool_light).max(0.0) * 0.34;

    let half_vec = warm_light.add(view).normalize();
    let spec = normal.dot(half_vec).max(0.0).powf(9.0) * spec_strength * lamp_att;

    let ndv = normal.dot(view).abs().clamp(0.0, 1.0);
    let rim = (1.0 - ndv).powf(2.2) * (0.30 + 0.70 * normal.y.max(0.0));

    let base_shade = (0.16 + warm_term * 0.66 + cool_term + rim * 0.20) * ao;
    let lum = (base_shade + spec * 0.44).clamp(0.08, 1.0);
    let mut col = palette.sample(base_shade, spec, rim);

    // Subtle warm golden tint closer to the cozy lamp
    let warm_glow = (lamp_att * 0.22).clamp(0.0, 0.28);
    col = col.lerp(Rgb::new(255.0, 204.0, 128.0), warm_glow);
    (lum, col)
}

#[inline]
fn bezier3(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    let u2 = u * u;
    let t2 = t * t;
    p0.scale(u2 * u)
        .add(p1.scale(3.0 * u2 * t))
        .add(p2.scale(3.0 * u * t2))
        .add(p3.scale(t2 * t))
}

#[inline]
fn bezier3_tangent(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f32) -> Vec3 {
    let u = 1.0 - t;
    p1.sub(p0)
        .scale(3.0 * u * u)
        .add(p2.sub(p1).scale(6.0 * u * t))
        .add(p3.sub(p2).scale(3.0 * t * t))
}

#[inline]
fn ease_out_cubic(x: f32) -> f32 {
    let inv = 1.0 - x.clamp(0.0, 1.0);
    1.0 - inv * inv * inv
}

// ============================================================================
// WebAssembly FFI exports (zero external dependencies, static GitHub Pages)
// ============================================================================

static mut ENGINE: Option<SceneRenderer> = None;

#[allow(static_mut_refs)]
fn engine_mut() -> &'static mut SceneRenderer {
    unsafe { ENGINE.get_or_insert_with(|| SceneRenderer::new(152, 72)) }
}

#[no_mangle]
pub extern "C" fn init(cols: u32, rows: u32) {
    engine_mut().resize(cols as usize, rows as usize);
}

#[no_mangle]
pub extern "C" fn set_aspect(char_aspect: f32) {
    engine_mut().set_char_aspect(char_aspect);
}

#[no_mangle]
pub extern "C" fn set_wind(strength: f32) {
    engine_mut().set_snow(strength);
}

#[no_mangle]
pub extern "C" fn set_pointer(nx: f32, ny: f32, active: u32) {
    engine_mut().set_pointer(nx, ny, active != 0);
}

#[no_mangle]
pub extern "C" fn trigger_rat() {
    engine_mut().trigger_rat();
}

#[no_mangle]
pub extern "C" fn set_intro_instant() {
    engine_mut().set_intro_instant();
}

#[no_mangle]
pub extern "C" fn render(dt: f32) {
    engine_mut().render(dt);
}

#[no_mangle]
pub extern "C" fn cols() -> u32 {
    engine_mut().cols() as u32
}

#[no_mangle]
pub extern "C" fn rows() -> u32 {
    engine_mut().rows() as u32
}

#[no_mangle]
pub extern "C" fn buffer_ptr() -> *const u8 {
    engine_mut().out_bytes().as_ptr()
}

#[no_mangle]
pub extern "C" fn buffer_len() -> u32 {
    engine_mut().out_bytes().len() as u32
}

#[no_mangle]
pub extern "C" fn copy_ascii_ptr() -> *const u8 {
    engine_mut().build_ascii_text().as_ptr()
}

#[no_mangle]
pub extern "C" fn copy_ascii_len() -> u32 {
    engine_mut().ascii_text.len() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_cozy_cat_snowy_window_flowers_and_thinking_rat() {
        let mut renderer = SceneRenderer::new(150, 68);
        renderer.set_intro_instant();
        renderer.trigger_rat();

        // Advance until the rat reaches Think phase (showing `?` thought bubble)
        let mut saw_scurry_in = false;
        let mut saw_think = false;
        let mut saw_question_mark = false;
        let mut saw_startled = false;
        let mut saw_exclamation = false;
        let mut saw_exited = false;
        let mut think_preview = String::new();

        for _ in 0..320 {
            renderer.render(0.05);
            match renderer.rat_phase() {
                RatPhase::ScurryIn => saw_scurry_in = true,
                RatPhase::Think => {
                    if !saw_think && renderer.rat.timer < 2.2 {
                        saw_think = true;
                        let text = String::from_utf8(renderer.build_ascii_text().to_vec()).unwrap();
                        if text.contains('?') {
                            saw_question_mark = true;
                        }
                        think_preview = text;
                    }
                }
                RatPhase::Startled => {
                    saw_startled = true;
                    let text = String::from_utf8(renderer.build_ascii_text().to_vec()).unwrap();
                    if text.contains('!') {
                        saw_exclamation = true;
                    }
                }
                RatPhase::Hidden if saw_startled => {
                    saw_exited = true;
                    break;
                }
                _ => {}
            }
        }

        assert!(saw_scurry_in, "Rat should scurry into frame");
        assert!(saw_think, "Rat should stop and sit up to think");
        assert!(saw_question_mark, "Thinking rat should show '?' thought bubble");
        assert!(saw_startled, "Rat should become startled noticing the cat");
        assert!(saw_exclamation, "Startled rat should flash '!' thought bubble");
        assert!(saw_exited, "Rat should scurry completely back out of frame");

        // Verify glyph integrity & rich density distribution
        let mut glyph_counts = [0usize; 8];
        let mut dots = 0usize;
        for chunk in renderer.out_bytes().chunks_exact(4) {
            let g = chunk[0];
            if g == b' ' {
                continue;
            }
            if g == b'.' {
                dots += 1;
                continue;
            }
            if g == b'?' || g == b'!' {
                continue;
            }
            let pos = DENSITY_RAMP.iter().position(|&c| c == g);
            assert!(pos.is_some(), "Unexpected character outside ASCII ramp: {:?}", g as char);
            glyph_counts[pos.unwrap()] += 1;
        }
        for (i, &cnt) in glyph_counts.iter().enumerate() {
            assert!(cnt > 30, "Symbol '{}' underrepresented ({})", DENSITY_RAMP[i] as char, cnt);
        }
        assert!(dots > 20, "Expected snowy/starry dots ({})", dots);

        println!("=== COZY CAT + SNOWY WINDOW + FLOWERS + THINKING RAT (150x68) ===\n{}", think_preview);
        println!("Glyph counts: {:?} | dots={}", glyph_counts, dots);
    }

    #[test]
    fn fits_cleanly_within_portrait_phone_grid_without_clipping() {
        let mut renderer = SceneRenderer::new(88, 86);
        renderer.set_char_aspect(0.54);
        renderer.set_intro_instant();
        renderer.render(0.016);

        let cols = renderer.cols();
        let rows = renderer.rows();
        let bytes = renderer.out_bytes();
        let mut scene_cells = 0usize;
        let mut left_edge = 0usize;
        let mut right_edge = 0usize;

        for row in 0..rows {
            for col in 0..cols {
                let g = bytes[(row * cols + col) * 4];
                if g != b' ' && g != b'.' {
                    scene_cells += 1;
                    if col == 0 {
                        left_edge += 1;
                    }
                    if col + 1 == cols {
                        right_edge += 1;
                    }
                }
            }
        }

        assert!(scene_cells > 1300, "Portrait mobile scene too sparse ({})", scene_cells);
        assert_eq!(left_edge, 0, "Scene clipped on left phone edge");
        assert_eq!(right_edge, 0, "Scene clipped on right phone edge");
    }
}
