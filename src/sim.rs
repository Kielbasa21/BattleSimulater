//! Core battle simulation — faithful Rust port of `<script id="sim">` in `index.html`.
//! Uses flat Structure-of-Arrays (SoA) vectors so WebAssembly can expose zero-copy typed-array views.

use crate::data::*;
use std::f32::consts::PI;

const TWO_PI: f32 = 6.283_185_5;

#[inline]
fn clamp_f(v: f32, a: f32, b: f32) -> f32 {
    if v < a { a } else if v > b { b } else { v }
}

#[inline]
fn clamp_i(v: i32, a: i32, b: i32) -> i32 {
    if v < a { a } else if v > b { b } else { v }
}

#[derive(Clone, Copy)]
pub struct Division {
    pub team: u8,
    pub order: u8,
    pub ax: f32,
    pub ay: f32,
    pub ox: f32,
    pub oy: f32,
    pub fx: f32,
    pub fy: f32,
    pub cx: f32,
    pub cy: f32,
    pub n: i32,
    pub ride: f32,
    pub rx: f32,
    pub ry: f32,
}

#[derive(Clone, Copy)]
pub struct InputState {
    pub mx: f32,
    pub my: f32,
    pub aim: f32,
    pub tx: f32,
    pub ty: f32,
    pub attack: bool,
    pub block: bool,
}

impl Default for InputState {
    fn default() -> Self {
        Self { mx: 0.0, my: 0.0, aim: 0.0, tx: 0.0, ty: 0.0, attack: false, block: false }
    }
}

pub struct SimOpts {
    pub seed: u32,
    pub gap: f32,
    pub archers: f32,
    pub cavalry: f32,
    pub hero: bool,
    pub auto_blue: bool,
    pub loadout: [u8; 6],
    /// kits[team][unit][slot], `< 0` means mixed
    pub kits: [[[i8; 5]; ND]; 2],
    pub plans: Option<[i32; 2]>,
    pub cav_plans: Option<[i32; 2]>,
}

impl Default for SimOpts {
    fn default() -> Self {
        Self {
            seed: 1,
            gap: 420.0,
            archers: 0.2,
            cavalry: 0.12,
            hero: false,
            auto_blue: false,
            loadout: DEFAULT_LOADOUT,
            kits: [[[-1; 5]; ND]; 2],
            plans: None,
            cav_plans: None,
        }
    }
}

pub struct Sim {
    seed: u32,
    pub n_total: usize,
    pub n_blue: i32,
    pub n_red: i32,
    pub width: f32,
    pub height: f32,

    // Per-soldier SoA buffers (exposed directly to JS)
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    pub px: Vec<f32>,
    pub py: Vec<f32>,
    pub vx: Vec<f32>,
    pub vy: Vec<f32>,
    pub ang: Vec<f32>,
    pub hp: Vec<f32>,
    pub max_hp: Vec<f32>,
    pub stam: Vec<f32>,
    pub max_stam: Vec<f32>,
    pub tier: Vec<u8>,
    pub str_stat: Vec<f32>,
    pub agi_stat: Vec<f32>,
    pub end_stat: Vec<f32>,
    pub vit_stat: Vec<f32>,
    pub timer: Vec<f32>,
    pub dur: Vec<f32>,
    pub cd: Vec<f32>,
    pub flash: Vec<f32>,
    pub slot_x: Vec<f32>,
    pub slot_y: Vec<f32>,
    pub push_x: Vec<f32>,
    pub push_y: Vec<f32>,
    pub last_hit: Vec<f32>,
    pub half: Vec<f32>,
    pub head_x: Vec<f32>,
    pub head_y: Vec<f32>,
    pub inv_mass: Vec<f32>,
    pub start_x: Vec<f32>,
    pub start_y: Vec<f32>,
    pub rad: Vec<f32>,
    pub mass: Vec<f32>,
    pub ride_out: Vec<f32>,
    pub ride_x: Vec<f32>,
    pub ride_y: Vec<f32>,
    pub pinned: Vec<f32>,
    pub bump: Vec<f32>,

    pub kit_idx: Vec<usize>,
    pub kit_code: Vec<u32>,
    pub kit_spent: Vec<u32>,
    pub mounted: Vec<u8>,
    pub kind: Vec<u8>,
    pub ammo: Vec<u8>,
    pub aim: Vec<i32>,
    pub team: Vec<u8>,
    pub div: Vec<u8>,
    pub state: Vec<u8>,
    pub alive: Vec<u8>,
    pub target: Vec<i32>,
    pub cell_of: Vec<i32>,
    pub live: Vec<i32>,
    pub n_live: usize,

    // Gear cache (armoury)
    armoury: Vec<Gear>,
    armoury_map: Vec<([u8; 6], u8, usize)>, // (pick, unit, idx)

    // Missiles SoA
    pub m_cap: usize,
    pub m_n: usize,
    pub m_x: Vec<f32>,
    pub m_y: Vec<f32>,
    pub m_vx: Vec<f32>,
    pub m_vy: Vec<f32>,
    pub m_life: Vec<f32>,
    pub m_dur: Vec<f32>,
    pub m_type: Vec<u8>,
    pub m_team: Vec<u8>,
    pub m_own: Vec<u8>,
    pub m_power: Vec<f32>,

    // Spatial grids
    gw: usize,
    gh: usize,
    cell_start: Vec<i32>,
    cell_fill: Vec<i32>,
    items: Vec<i32>,
    cw: usize,
    ch: usize,
    cn: usize,
    c_count: [Vec<f32>; 2],
    c_x: [Vec<f32>; 2],
    c_y: [Vec<f32>; 2],
    goal: [Vec<i32>; 2],

    // Contacts
    con_a: Vec<i32>,
    con_b: Vec<i32>,
    n_con: usize,

    // Divisions (flat exported summary kept in sync via sync_divs)
    pub divs: Vec<Division>,
    pub div_order: [u8; 2 * ND],
    pub div_cx: [f32; 2 * ND],
    pub div_cy: [f32; 2 * ND],
    pub div_n: [i32; 2 * ND],
    rides: [bool; 2 * ND],

    // Events & dead
    pub ev_n: usize,
    pub ev_type: Vec<u8>,
    pub ev_x: Vec<f32>,
    pub ev_y: Vec<f32>,
    pub ev_t: Vec<u8>,
    pub dead: Vec<i32>,

    // Counters & hero state
    pub tick: u32,
    pub time: f32,
    pub count: [i32; 2],
    pub hero: i32,
    pub hero_kills: i32,
    pub hero_timer: f32,
    pub hero_x: f32,
    pub hero_y: f32,
    pub hero_ride: f32,
    pub promotions: i32,
    pub input: InputState,
    pub loadout: [u8; 6],
    pub gear: Gear,
    opts_hero: bool,
    opts_auto_blue: bool,
    plans: [i32; 2],
    cav_plans: [i32; 2],
    stage: [i32; 2],
}

impl Sim {
    pub fn new(n_blue: usize, n_red: usize, opts: SimOpts) -> Self {
        let mut seed = opts.seed;
        let mut rnd = || -> f32 {
            seed = seed.wrapping_add(0x6D2B_79F5);
            let mut t = (seed ^ (seed >> 15)).wrapping_mul(1 | seed);
            t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
            ((t ^ (t >> 14)) as f64 / 4_294_967_296.0) as f32
        };

        let n_total = n_blue + n_red;
        let m_cap = n_total + 64;

        let comp_archers = [
            ((n_blue as f32) * opts.archers).round() as i32,
            ((n_red as f32) * opts.archers).round() as i32,
        ];
        let comp_cav = [
            ((n_blue as f32) * opts.cavalry).round() as i32,
            ((n_red as f32) * opts.cavalry).round() as i32,
        ];
        let comp_inf = [
            n_blue as i32 - comp_archers[0] - comp_cav[0],
            n_red as i32 - comp_archers[1] - comp_cav[1],
        ];

        let mut rides = [false; 2 * ND];
        for d in 0..(2 * ND) {
            let k = d % ND;
            let t = d / ND;
            let has = |u: usize| -> bool {
                let c = opts.kits[t][u][4];
                if c >= 0 && (c as usize) < NUM_MOUNTS {
                    c != 0
                } else {
                    u == CAV as usize
                }
            };
            rides[d] = if k > 2 {
                has(k)
            } else {
                has(ARMS as usize) || has(SPEAR as usize) || has(THROW as usize)
            };
        }

        let sp_of = |d: usize| -> f32 { if rides[d] { 16.0 } else { CFG_SPACING } };
        let front_of = |k: usize, n: f32| -> f32 {
            (n * if k == 3 { 4.0 } else { CFG_FRONTAGE_FACTOR }).sqrt().ceil().max(1.0)
        };

        let widest = (0..2)
            .map(|t| {
                let inf_third = (comp_inf[t] as f32) / 3.0;
                let cav_w = if comp_cav[t] > 0 {
                    front_of(4, comp_cav[t] as f32) * sp_of(t * ND + 4) + 26.0
                } else {
                    0.0
                };
                front_of(0, inf_third) * sp_of(t * ND) * 3.0 + 52.0 + 2.0 * cav_w
            })
            .fold(0.0f32, f32::max);

        let snap = |v: f32| -> f32 { (v / (2.0 * CFG_COARSE)).ceil() * 2.0 * CFG_COARSE };
        let height = snap(800.0f32.max(widest + 160.0));
        let width = snap(height * 1.6);

        let gw = (width / CFG_CELL).ceil() as usize + 1;
        let gh = (height / CFG_CELL).ceil() as usize + 1;
        let cw = (width / CFG_COARSE).ceil() as usize + 1;
        let ch = (height / CFG_COARSE).ceil() as usize + 1;
        let cn = cw * ch;

        let mut divs = Vec::with_capacity(2 * ND);
        for d in 0..(2 * ND) {
            let team = if d < ND { BLUE } else { RED };
            divs.push(Division {
                team,
                order: HOLD,
                ax: 0.0, ay: 0.0, ox: 0.0, oy: 0.0,
                fx: if team == BLUE { 1.0 } else { -1.0 }, fy: 0.0,
                cx: 0.0, cy: 0.0, n: 0, ride: 0.0, rx: 0.0, ry: 0.0,
            });
        }

        let initial_gear = build_gear(&opts.loadout, -1);
        let plans = opts.plans.unwrap_or_else(|| [((rnd() * 3.0) as i32).min(2), ((rnd() * 3.0) as i32).min(2)]);
        let cav_plans = opts.cav_plans.unwrap_or_else(|| [((rnd() * 2.0) as i32).min(1), ((rnd() * 2.0) as i32).min(1)]);

        let mut sim = Self {
            seed: 0,
            n_total,
            n_blue: n_blue as i32,
            n_red: n_red as i32,
            width,
            height,
            x: vec![0.0; n_total],
            y: vec![0.0; n_total],
            px: vec![0.0; n_total],
            py: vec![0.0; n_total],
            vx: vec![0.0; n_total],
            vy: vec![0.0; n_total],
            ang: vec![0.0; n_total],
            hp: vec![0.0; n_total],
            max_hp: vec![0.0; n_total],
            stam: vec![0.0; n_total],
            max_stam: vec![CFG_STAMINA; n_total],
            tier: vec![0; n_total],
            str_stat: vec![10.0; n_total],
            agi_stat: vec![10.0; n_total],
            end_stat: vec![10.0; n_total],
            vit_stat: vec![10.0; n_total],
            timer: vec![0.0; n_total],
            dur: vec![0.0; n_total],
            cd: vec![0.0; n_total],
            flash: vec![0.0; n_total],
            slot_x: vec![0.0; n_total],
            slot_y: vec![0.0; n_total],
            push_x: vec![0.0; n_total],
            push_y: vec![0.0; n_total],
            last_hit: vec![-9.0; n_total],
            half: vec![0.0; n_total],
            head_x: vec![0.0; n_total],
            head_y: vec![0.0; n_total],
            inv_mass: vec![0.0; n_total],
            start_x: vec![0.0; n_total],
            start_y: vec![0.0; n_total],
            rad: vec![0.0; n_total],
            mass: vec![0.0; n_total],
            ride_out: vec![0.0; n_total],
            ride_x: vec![0.0; n_total],
            ride_y: vec![0.0; n_total],
            pinned: vec![0.0; n_total],
            bump: vec![0.0; n_total],
            kit_idx: vec![0; n_total],
            kit_code: vec![0; n_total],
            kit_spent: vec![0; n_total],
            mounted: vec![0; n_total],
            kind: vec![0; n_total],
            ammo: vec![0; n_total],
            aim: vec![-1; n_total],
            team: vec![0; n_total],
            div: vec![0; n_total],
            state: vec![0; n_total],
            alive: vec![0; n_total],
            target: vec![-1; n_total],
            cell_of: vec![0; n_total],
            live: vec![0; n_total],
            n_live: 0,
            armoury: Vec::with_capacity(64),
            armoury_map: Vec::with_capacity(64),
            m_cap,
            m_n: 0,
            m_x: vec![0.0; m_cap],
            m_y: vec![0.0; m_cap],
            m_vx: vec![0.0; m_cap],
            m_vy: vec![0.0; m_cap],
            m_life: vec![0.0; m_cap],
            m_dur: vec![0.0; m_cap],
            m_type: vec![0; m_cap],
            m_team: vec![0; m_cap],
            m_own: vec![0; m_cap],
            m_power: vec![1.0; m_cap],
            gw,
            gh,
            cell_start: vec![0; gw * gh + 1],
            cell_fill: vec![0; gw * gh],
            items: vec![0; n_total],
            cw,
            ch,
            cn,
            c_count: [vec![0.0; cn], vec![0.0; cn]],
            c_x: [vec![0.0; cn], vec![0.0; cn]],
            c_y: [vec![0.0; cn], vec![0.0; cn]],
            goal: [vec![-1; cn], vec![-1; cn]],
            con_a: vec![0; n_total * 8 + 64],
            con_b: vec![0; n_total * 8 + 64],
            n_con: 0,
            divs,
            div_order: [HOLD; 2 * ND],
            div_cx: [0.0; 2 * ND],
            div_cy: [0.0; 2 * ND],
            div_n: [0; 2 * ND],
            rides,
            ev_n: 0,
            ev_type: vec![0; EV_MAX],
            ev_x: vec![0.0; EV_MAX],
            ev_y: vec![0.0; EV_MAX],
            ev_t: vec![0; EV_MAX],
            dead: Vec::new(),
            tick: 0,
            time: 0.0,
            count: [n_blue as i32, n_red as i32],
            hero: -1,
            hero_kills: 0,
            hero_timer: 0.0,
            hero_x: 0.0,
            hero_y: 0.0,
            hero_ride: 0.0,
            promotions: 0,
            input: InputState::default(),
            loadout: opts.loadout,
            gear: initial_gear,
            opts_hero: opts.hero,
            opts_auto_blue: opts.auto_blue,
            plans,
            cav_plans,
            stage: [0, 0],
        };

        // Spawn soldiers interleaved by index so update order favors neither team.
        let mut left = [n_blue as i32, n_red as i32];
        let mut placed = [0i32; 2];
        let mut inf = [0i32; 2];
        let mut issued = [[0u32; ND]; 2];
        for i in 0..n_total {
            let mut t = i & 1;
            if left[t] == 0 {
                t = 1 - t;
            }
            left[t] -= 1;
            let j = placed[t];
            placed[t] += 1;
            let (k, d) = if j < comp_archers[t] {
                (ARCHER, 3usize)
            } else if j < comp_archers[t] + comp_cav[t] {
                (CAV, 4usize)
            } else {
                let c = inf[t];
                inf[t] += 1;
                let m = (c / 3) % 20;
                let dv = (c % 3) as usize;
                let kd = if m < 8 { ARMS } else if m < 15 { SPEAR } else { THROW };
                (kd, dv)
            };
            sim.team[i] = t as u8;
            sim.kind[i] = k;
            sim.div[i] = (t * ND + d) as u8;
            let seq = issued[t][k as usize];
            issued[t][k as usize] += 1;
            let pick = pick_kit(k as usize, &opts.kits[t][k as usize], seq);
            let kidx = sim.get_or_add_gear(pick, k);
            let g = sim.armoury[kidx];
            let tier = pick_tier(k as usize, seq);
            let st = compute_stats(Some(k as usize), tier);
            sim.tier[i] = tier;
            sim.str_stat[i] = st.strength;
            sim.agi_stat[i] = st.agility;
            sim.end_stat[i] = st.endurance;
            sim.vit_stat[i] = st.vitality;
            sim.kit_idx[i] = kidx;
            sim.kit_code[i] = g.code;
            sim.kit_spent[i] = g.spent;
            sim.mounted[i] = if g.mounted { 1 } else { 0 };
            let scaled_hp = g.hp * st.hp_mul();
            let scaled_stam = CFG_STAMINA * st.stam_mul();
            sim.hp[i] = scaled_hp;
            sim.max_hp[i] = scaled_hp;
            sim.rad[i] = g.rad;
            sim.half[i] = g.half;
            sim.mass[i] = g.mass;
            sim.ammo[i] = g.ranged.map(|r| r.ammo).unwrap_or(0);
            sim.stam[i] = scaled_stam;
            sim.max_stam[i] = scaled_stam;
            sim.alive[i] = 1;
            sim.live[sim.n_live] = i as i32;
            sim.n_live += 1;
            sim.ang[i] = if t == 0 { 0.0 } else { PI };
            sim.head_x[i] = if t == 0 { 1.0 } else { -1.0 };
            sim.head_y[i] = 0.0;
            sim.cd[i] = rnd() * 0.6;
            sim.last_hit[i] = -9.0;
            sim.x[i] = if t == 0 { 1.0 } else { width - 1.0 };
            sim.y[i] = rnd() * height;
        }

        // Initial layout
        for t in 0..2 {
            let dir = if t == 0 { 1.0 } else { -1.0 };
            let n = (comp_inf[t] as f32) / 3.0;
            let cx = width * 0.5 - dir * (opts.gap * 0.5 + (n / front_of(0, n)).ceil() * sim.depth_of(t * ND) * 0.5);
            sim.layout(t, ALL_DIVS, cx, height * 0.5, dir, 0.0);
        }
        for i in 0..n_total {
            let d = sim.divs[sim.div[i] as usize];
            let sx = clamp_f(d.ax + sim.slot_x[i], 6.0, width - 6.0);
            let sy = clamp_f(d.ay + sim.slot_y[i], 6.0, height - 6.0);
            sim.x[i] = sx;
            sim.px[i] = sx;
            sim.y[i] = sy;
            sim.py[i] = sy;
        }
        if opts.hero {
            let mut best = -1i32;
            let mut bd = 1e18f32;
            for i in 0..n_total {
                if sim.team[i] == BLUE && sim.div[i] < 3 {
                    let d = (sim.y[i] - height * 0.5).abs() - 4.0 * sim.x[i];
                    if d < bd {
                        bd = d;
                        best = i as i32;
                    }
                }
            }
            if best >= 0 {
                let bi = best as usize;
                sim.make_hero(bi);
                let nx = (width - 20.0).min(sim.x[bi] + 40.0);
                sim.x[bi] = nx;
                sim.px[bi] = nx;
                sim.hero_x = nx;
            }
        }
        sim.seed = seed;
        sim.update_field();
        sim.sync_divs();
        sim
    }

    #[inline]
    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_add(0x6D2B_79F5);
        let mut t = (self.seed ^ (self.seed >> 15)).wrapping_mul(1 | self.seed);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        ((t ^ (t >> 14)) as f64 / 4_294_967_296.0) as f32
    }

    fn get_or_add_gear(&mut self, pick: [u8; 6], unit: u8) -> usize {
        for (p, u, idx) in &self.armoury_map {
            if *u == unit && *p == pick {
                return *idx;
            }
        }
        let g = build_gear(&pick, unit as i32);
        let idx = self.armoury.len();
        self.armoury.push(g);
        self.armoury_map.push((pick, unit, idx));
        idx
    }

    #[inline]
    fn gear_of(&self, i: usize) -> Gear {
        self.armoury[self.kit_idx[i]]
    }

    #[inline]
    fn spacing_of(&self, d: usize) -> f32 {
        if self.rides[d] { 16.0 } else { CFG_SPACING }
    }

    #[inline]
    fn depth_of(&self, d: usize) -> f32 {
        if self.rides[d] { 27.0 } else { CFG_SPACING }
    }

    #[inline]
    fn front_of(k: usize, n: usize) -> usize {
        let f = ((n as f32) * if k == 3 { 4.0 } else { CFG_FRONTAGE_FACTOR }).sqrt().ceil() as usize;
        f.max(1)
    }

    #[inline]
    fn extent(&self, i: usize, dx: f32, dy: f32) -> f32 {
        let h = self.half[i];
        self.rad[i] + if h != 0.0 { h * (dx * self.head_x[i] + dy * self.head_y[i]).abs() } else { 0.0 }
    }

    pub fn landing(&self, tx: f32, ty: f32) -> (f32, f32) {
        let dx = tx - self.hero_x;
        let dy = ty - self.hero_y;
        let mut d = (dx * dx + dy * dy).sqrt();
        if d == 0.0 { d = 1.0; }
        let range = self.gear.ranged.map(|r| r.range).unwrap_or(d);
        let k = (range / d).min(1.0);
        (self.hero_x + dx * k, self.hero_y + dy * k)
    }

    #[inline]
    fn emit(&mut self, ev_type: u8, ex: f32, ey: f32, t: u8) {
        if self.ev_n >= EV_MAX { return; }
        let k = self.ev_n;
        self.ev_n += 1;
        self.ev_type[k] = ev_type;
        self.ev_x[k] = ex;
        self.ev_y[k] = ey;
        self.ev_t[k] = t;
    }

    #[inline]
    fn set_state(&mut self, i: usize, s: u8, t: f32) {
        self.state[i] = s;
        self.timer[i] = t;
        self.dur[i] = t;
    }

    fn make_hero(&mut self, i: usize) {
        let g = build_gear(&self.loadout, -1);
        self.gear = g;
        let idx = self.armoury.len();
        self.armoury.push(g);
        self.kit_idx[i] = idx;
        self.kit_code[i] = g.code;
        self.kit_spent[i] = g.spent;
        self.mounted[i] = if g.mounted { 1 } else { 0 };
        let st = compute_stats(None, TIER_VETERAN);
        self.tier[i] = TIER_VETERAN;
        self.str_stat[i] = st.strength;
        self.agi_stat[i] = st.agility;
        self.end_stat[i] = st.endurance;
        self.vit_stat[i] = st.vitality;
        self.hero = i as i32;
        let scaled_hp = g.hp * st.hp_mul();
        let scaled_stam = CFG_STAMINA * st.stam_mul();
        self.hp[i] = scaled_hp;
        self.max_hp[i] = scaled_hp;
        self.stam[i] = scaled_stam;
        self.max_stam[i] = scaled_stam;
        self.target[i] = -1;
        self.set_state(i, IDLE, 0.0);
        self.ammo[i] = g.ranged.map(|r| r.ammo).unwrap_or(0);
        self.cd[i] = 0.0;
        self.bump[i] = 0.0;
        self.hero_ride = self.ang[i];
        self.rad[i] = g.rad;
        self.half[i] = g.half;
        self.head_x[i] = self.ang[i].cos();
        self.head_y[i] = self.ang[i].sin();
        self.mass[i] = g.mass;
        self.hero_x = self.x[i];
        self.hero_y = self.y[i];
    }

    fn sync_divs(&mut self) {
        for d in 0..(2 * ND) {
            self.div_order[d] = self.divs[d].order;
            self.div_cx[d] = self.divs[d].cx;
            self.div_cy[d] = self.divs[d].cy;
            self.div_n[d] = self.divs[d].n;
        }
    }

    // ---------- layout & commands ----------
    fn layout(&mut self, t: usize, mask: u32, cx: f32, cy: f32, fx: f32, fy: f32) -> Vec<(usize, f32)> {
        let lx = -fy;
        let ly = fx;
        struct Group {
            k: usize,
            d_idx: usize,
            sp: f32,
            dp: f32,
            m: Vec<usize>,
            lat: f32,
            w: f32,
            depth: f32,
            back: f32,
        }
        let mut sel: Vec<Group> = Vec::new();
        for k in 0..ND {
            if ((mask >> k) & 1) == 0 { continue; }
            let d_idx = t * ND + k;
            let mut m = Vec::new();
            for q in 0..self.n_live {
                let i = self.live[q] as usize;
                if self.alive[i] != 0 && self.div[i] as usize == d_idx && i as i32 != self.hero {
                    m.push(i);
                }
            }
            if m.is_empty() { continue; }
            let mut lat_sum = 0.0f32;
            for &i in &m { lat_sum += self.x[i] * lx + self.y[i] * ly; }
            let cols = Self::front_of(k, m.len());
            let sp = self.spacing_of(d_idx);
            let dp = self.depth_of(d_idx);
            let rows = (m.len() + cols - 1) / cols;
            let lat = if self.tick == 0 { k as f32 } else { lat_sum / (m.len() as f32) };
            sel.push(Group { k, d_idx, sp, dp, m, lat, w: (cols as f32) * sp, depth: (rows as f32) * dp, back: 0.0 });
        }

        let has_foot = sel.iter().any(|g| g.k < 3);
        let mut row_indices: Vec<usize> = (0..sel.len())
            .filter(|&idx| if has_foot { sel[idx].k < 3 } else { true })
            .collect();
        row_indices.sort_by(|&a, &b| sel[a].lat.partial_cmp(&sel[b].lat).unwrap_or(std::cmp::Ordering::Equal));
        let gap = 26.0f32;
        let width_sum: f32 = row_indices.iter().map(|&idx| sel[idx].w).sum::<f32>()
            + if row_indices.is_empty() { 0.0 } else { gap * ((row_indices.len() - 1) as f32) };
        let max_depth = row_indices.iter().map(|&idx| sel[idx].depth).fold(0.0f32, f32::max);

        let w_world = self.width;
        let h_world = self.height;
        let mut put = |g: &mut Group, side: f32, fwd: f32| {
            let r = (g.w.max(g.depth) * 0.5 + 8.0).min(h_world * 0.5);
            let d = &mut self.divs[g.d_idx];
            d.ax = clamp_f(cx + lx * side + fx * fwd, r, w_world - r);
            d.ay = clamp_f(cy + ly * side + fy * fwd, r, h_world - r);
            d.fx = fx;
            d.fy = fy;
            g.back = max_depth * 0.5 + 26.0;
            Self::assign_slots(&self.kind, &self.x, &self.y, &mut self.slot_x, &mut self.slot_y, g.k, &mut g.m, g.sp, g.dp, fx, fy);
        };

        let mut off = -width_sum * 0.5;
        for &idx in &row_indices {
            let hw = sel[idx].w * 0.5;
            put(&mut sel[idx], off + hw, 0.0);
            off += sel[idx].w + gap;
        }
        if has_foot {
            for g in &mut sel {
                if g.k == 3 {
                    let fwd = -(max_depth * 0.5 + g.depth * 0.5 + 22.0);
                    put(g, 0.0, fwd);
                }
                if g.k == 4 {
                    let sign = if self.tick == 0 || g.lat > cx * lx + cy * ly { 1.0 } else { -1.0 };
                    let side = sign * (width_sum * 0.5 + gap + g.w * 0.5);
                    put(g, side, 0.0);
                }
            }
        }
        sel.into_iter().map(|g| (g.d_idx, g.back)).collect()
    }

    fn assign_slots(
        kind: &[u8], x: &[f32], y: &[f32],
        slot_x: &mut [f32], slot_y: &mut [f32],
        k: usize, m: &mut [usize], sp: f32, dp: f32, fx: f32, fy: f32,
    ) {
        const RANK: [u8; 5] = [1, 0, 2, 0, 0];
        let lx = -fy;
        let ly = fx;
        let cols = Self::front_of(k, m.len());
        let rows = (m.len() + cols - 1) / cols;
        m.sort_by(|&a, &b| {
            let ra = RANK[kind[a] as usize];
            let rb = RANK[kind[b] as usize];
            ra.cmp(&rb).then_with(|| {
                let da = x[b] * fx + y[b] * fy;
                let db = x[a] * fx + y[a] * fy;
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })
        });
        for r in 0..rows {
            let start = r * cols;
            let end = ((r + 1) * cols).min(m.len());
            let row = &mut m[start..end];
            row.sort_by(|&a, &b| {
                let la = x[a] * lx + y[a] * ly;
                let lb = x[b] * lx + y[b] * ly;
                la.partial_cmp(&lb).unwrap_or(std::cmp::Ordering::Equal)
            });
            let rlen = row.len();
            for (c, &idx) in row.iter().enumerate() {
                let f = ((rows - 1) as f32 * 0.5 - r as f32) * dp;
                let s = (c as f32 - (rlen - 1) as f32 * 0.5) * sp;
                slot_x[idx] = fx * f + lx * s;
                slot_y[idx] = fy * f + ly * s;
            }
        }
    }

    fn enemy_dir(&self, t: usize, from_x: f32, from_y: f32) -> (f32, f32) {
        let mut sx = 0.0f32;
        let mut sy = 0.0f32;
        let mut n = 0i32;
        let e = (1 - t) * ND;
        for k in 0..ND {
            let d = &self.divs[e + k];
            sx += d.cx * (d.n as f32);
            sy += d.cy * (d.n as f32);
            n += d.n;
        }
        if n == 0 {
            return (if t == 0 { 1.0 } else { -1.0 }, 0.0);
        }
        let dx = sx / (n as f32) - from_x;
        let dy = sy / (n as f32) - from_y;
        let mut l = (dx * dx + dy * dy).sqrt();
        if l == 0.0 { l = 1.0; }
        (dx / l, dy / l)
    }

    fn plan_ride(&mut self, t: usize, d_idx: usize) {
        let e = (1 - t) * ND;
        let a = self.divs[e + 3];
        let d = self.divs[d_idx];
        self.divs[d_idx].ride = 0.0;
        if a.n < 5 || d.n == 0 { return; }
        let mut ix = 0.0f32;
        let mut iy = 0.0f32;
        let mut n = 0i32;
        for k in 0..3 {
            let inf = self.divs[e + k];
            ix += inf.cx * (inf.n as f32);
            iy += inf.cy * (inf.n as f32);
            n += inf.n;
        }
        if n == 0 { return; }
        ix /= n as f32;
        iy /= n as f32;
        let mut fx = ix - d.cx;
        let mut fy = iy - d.cy;
        let bx = a.cx - ix;
        let by = a.cy - iy;
        let bl = (bx * bx + by * by).sqrt();
        if bl < 20.0 || fx * bx + fy * by < 0.0 { return; }
        fx = bx / bl;
        fy = by / bl;
        let lx = -fy;
        let ly = fx;
        let mut half_w = 0.0f32;
        for k in 0..3 {
            let inf = self.divs[e + k];
            if inf.n > 0 {
                let w = ((inf.cx - ix) * lx + (inf.cy - iy) * ly).abs()
                    + (Self::front_of(k, inf.n as usize) as f32) * self.spacing_of(e + k) * 0.5;
                if w > half_w { half_w = w; }
            }
        }
        let side = if (d.cx - ix) * lx + (d.cy - iy) * ly > 0.0 { 1.0 } else { -1.0 };
        let out = side * (half_w + 110.0);
        self.divs[d_idx].rx = clamp_f(ix + lx * out + fx * 10.0, 60.0, self.width - 60.0);
        self.divs[d_idx].ry = clamp_f(iy + ly * out + fy * 10.0, 60.0, self.height - 60.0);
        self.divs[d_idx].ride = 9.0;
    }

    pub fn command(&mut self, t: usize, mask: u32, order: u8, mx: f32, my: f32) {
        self.update_field();
        if order == CHARGE {
            for k in 0..ND {
                if ((mask >> k) & 1) == 0 { continue; }
                let d_idx = t * ND + k;
                if k == 4 && self.divs[d_idx].order != CHARGE {
                    self.plan_ride(t, d_idx);
                }
                self.divs[d_idx].order = CHARGE;
            }
            self.sync_divs();
            return;
        }
        if order == MOVE || order == FOLLOW {
            let gx = if order == MOVE { clamp_f(mx, 20.0, self.width - 20.0) } else { self.hero_x };
            let gy = if order == MOVE { clamp_f(my, 20.0, self.height - 20.0) } else { self.hero_y };
            let (fx, fy) = self.enemy_dir(t, gx, gy);
            let placed = self.layout(t, mask, gx, gy, fx, fy);
            for (d_idx, back) in placed {
                let d = &mut self.divs[d_idx];
                d.order = order;
                d.ox = d.ax - gx - fx * back;
                d.oy = d.ay - gy - fy * back;
            }
            self.sync_divs();
            return;
        }
        for k in 0..ND {
            if ((mask >> k) & 1) == 0 { continue; }
            let d_idx = t * ND + k;
            if self.divs[d_idx].n == 0 { continue; }
            let was_formed = self.divs[d_idx].order == HOLD || self.divs[d_idx].order == WALL;
            if !was_formed {
                let (cx, cy) = (self.divs[d_idx].cx, self.divs[d_idx].cy);
                let (fx, fy) = self.enemy_dir(t, cx, cy);
                self.layout(t, 1 << k, cx, cy, fx, fy);
            }
            self.divs[d_idx].order = order;
        }
        self.sync_divs();
    }

    // ---------- spatial structures ----------
    fn build_grid(&mut self) {
        self.cell_fill.fill(0);
        let gw = self.gw as i32;
        for q in 0..self.n_live {
            let i = self.live[q] as usize;
            let cx = clamp_i((self.x[i] / CFG_CELL) as i32, 0, gw - 1);
            let cy = clamp_i((self.y[i] / CFG_CELL) as i32, 0, self.gh as i32 - 1);
            let c = (cy * gw + cx) as usize;
            self.cell_of[i] = c as i32;
            self.cell_fill[c] += 1;
        }
        let mut s = 0i32;
        for c in 0..self.cell_fill.len() {
            self.cell_start[c] = s;
            s += self.cell_fill[c];
            self.cell_fill[c] = self.cell_start[c];
        }
        self.cell_start[self.cell_fill.len()] = s;
        for q in 0..self.n_live {
            let i = self.live[q] as usize;
            let c = self.cell_of[i] as usize;
            let pos = self.cell_fill[c] as usize;
            self.cell_fill[c] += 1;
            self.items[pos] = i as i32;
        }
    }

    fn update_field(&mut self) {
        for t in 0..2 {
            self.c_count[t].fill(0.0);
            self.c_x[t].fill(0.0);
            self.c_y[t].fill(0.0);
        }
        for d in &mut self.divs {
            d.cx = 0.0;
            d.cy = 0.0;
            d.n = 0;
        }
        let cw = self.cw as i32;
        let ch = self.ch as i32;
        for q in 0..self.n_live {
            let i = self.live[q] as usize;
            if self.alive[i] == 0 { continue; }
            let t = self.team[i] as usize;
            let cx = clamp_i((self.x[i] / CFG_COARSE) as i32, 0, cw - 1);
            let cy = clamp_i((self.y[i] / CFG_COARSE) as i32, 0, ch - 1);
            let c = (cy * cw + cx) as usize;
            self.c_count[t][c] += 1.0;
            self.c_x[t][c] += self.x[i];
            self.c_y[t][c] += self.y[i];
            if i as i32 != self.hero {
                let d = &mut self.divs[self.div[i] as usize];
                d.cx += self.x[i];
                d.cy += self.y[i];
                d.n += 1;
            }
        }
        for d in &mut self.divs {
            if d.n > 0 {
                let inv = 1.0 / (d.n as f32);
                d.cx *= inv;
                d.cy *= inv;
            }
        }
        for t in 0..2 {
            let e = 1 - t;
            for c in 0..self.cn {
                let cnt = self.c_count[e][c];
                if cnt > 0.0 {
                    self.c_x[e][c] /= cnt;
                    self.c_y[e][c] /= cnt;
                    self.goal[t][c] = c as i32;
                } else {
                    self.goal[t][c] = -1;
                }
            }
            let (g, ex, ey) = (&mut self.goal[t], &self.c_x[e], &self.c_y[e]);
            let relax = |g: &mut [i32], c: usize, cxm: f32, cym: f32, o: usize| {
                let s = g[o];
                if s < 0 { return; }
                let cur = g[c];
                if cur < 0 { g[c] = s; return; }
                let su = s as usize;
                let cu = cur as usize;
                let a = ex[su] - cxm;
                let b = ey[su] - cym;
                let p = ex[cu] - cxm;
                let r = ey[cu] - cym;
                if a * a + b * b < p * p + r * r {
                    g[c] = s;
                }
            };
            let cwu = self.cw;
            let chu = self.ch;
            for j in 0..chu {
                let my = (j as f32 + 0.5) * CFG_COARSE;
                for i in 0..cwu {
                    let c = j * cwu + i;
                    let mx = (i as f32 + 0.5) * CFG_COARSE;
                    if i > 0 { relax(g, c, mx, my, c - 1); }
                    if j > 0 {
                        relax(g, c, mx, my, c - cwu);
                        if i > 0 { relax(g, c, mx, my, c - cwu - 1); }
                        if i + 1 < cwu { relax(g, c, mx, my, c - cwu + 1); }
                    }
                }
            }
            for j in (0..chu).rev() {
                let my = (j as f32 + 0.5) * CFG_COARSE;
                for i in (0..cwu).rev() {
                    let c = j * cwu + i;
                    let mx = (i as f32 + 0.5) * CFG_COARSE;
                    if i + 1 < cwu { relax(g, c, mx, my, c + 1); }
                    if j + 1 < chu {
                        relax(g, c, mx, my, c + cwu);
                        if i + 1 < cwu { relax(g, c, mx, my, c + cwu + 1); }
                        if i > 0 { relax(g, c, mx, my, c + cwu - 1); }
                    }
                }
            }
        }
    }

    fn find_target(&self, i: usize, sight: f32) -> i32 {
        let t = self.team[i];
        let xi = self.x[i];
        let yi = self.y[i];
        let gx = (xi / CFG_CELL) as i32;
        let gy = (yi / CFG_CELL) as i32;
        let gw = self.gw as i32;
        let gh = self.gh as i32;
        let max_r = (sight / CFG_CELL).ceil() as i32;
        let mut best = -1i32;
        let mut bd = sight * sight;
        for r in 0..=max_r {
            let safe = (r - 1) as f32 * CFG_CELL;
            if best >= 0 && r > 0 && bd <= safe * safe { break; }
            let y0 = 0.max(gy - r);
            let y1 = (gh - 1).min(gy + r);
            for j in y0..=y1 {
                let step = if j == gy - r || j == gy + r { 1 } else { 1.max(2 * r) };
                let mut k = gx - r;
                while k <= gx + r {
                    if k >= 0 && k < gw {
                        let c = (j * gw + k) as usize;
                        for q in self.cell_start[c]..self.cell_start[c + 1] {
                            let o = self.items[q as usize] as usize;
                            if self.team[o] == t || self.alive[o] == 0 { continue; }
                            let dx = self.x[o] - xi;
                            let dy = self.y[o] - yi;
                            let d = dx * dx + dy * dy;
                            if d < bd {
                                bd = d;
                                best = o as i32;
                            }
                        }
                    }
                    k += step;
                }
            }
        }
        best
    }

    fn find_shot(&mut self, i: usize) -> i32 {
        let t = self.team[i] as usize;
        let e = 1 - t;
        let cx = clamp_i((self.x[i] / CFG_COARSE) as i32, 0, self.cw as i32 - 1);
        let cy = clamp_i((self.y[i] / CFG_COARSE) as i32, 0, self.ch as i32 - 1);
        let g = self.goal[t][(cy * self.cw as i32 + cx) as usize];
        let range = match self.gear_of(i).ranged {
            Some(r) => r.range,
            None => return -1,
        };
        if g < 0 { return -1; }
        let gu = g as usize;
        let dx_g = self.c_x[e][gu] - self.x[i];
        let dy_g = self.c_y[e][gu] - self.y[i];
        if (dx_g * dx_g + dy_g * dy_g).sqrt() > range + 60.0 { return -1; }
        let gw = self.gw as i32;
        let gh = self.gh as i32;
        for tries in 0..6 {
            let j = if tries != 0 { 90.0 } else { 0.0 };
            let rx = (self.rnd() - 0.5) * j;
            let ry = (self.rnd() - 0.5) * j;
            let gx = clamp_i(((self.c_x[e][gu] + rx) / CFG_CELL) as i32, 0, gw - 1);
            let gy = clamp_i(((self.c_y[e][gu] + ry) / CFG_CELL) as i32, 0, gh - 1);
            let c = (gy * gw + gx) as usize;
            for q in self.cell_start[c]..self.cell_start[c + 1] {
                let o = self.items[q as usize] as usize;
                if self.team[o] as usize == e && self.alive[o] != 0 {
                    let dx = self.x[o] - self.x[i];
                    let dy = self.y[o] - self.y[i];
                    if (dx * dx + dy * dy).sqrt() < range {
                        return o as i32;
                    }
                }
            }
        }
        -1
    }

    // ---------- combat ----------
    fn begin_attack(&mut self, i: usize) {
        let hero = i as i32 == self.hero;
        let k = self.gear_of(i).melee;
        let spd = self.agi_stat[i] / 10.0;
        self.set_state(i, WINDUP, k.windup / spd);
        self.stam[i] -= k.cost;
        let j = if hero { self.find_target(i, CFG_SIGHT) } else { self.target[i] };
        if j < 0 || j == self.hero { return; }
        let ju = j as usize;
        if self.alive[ju] == 0 || (self.state[ju] != IDLE && self.state[ju] != BLOCK) || self.stam[ju] < 20.0 { return; }
        let dx = self.x[i] - self.x[ju];
        let dy = self.y[i] - self.y[ju];
        let mut d = (dx * dx + dy * dy).sqrt();
        if d == 0.0 { d = 1.0; }
        if (dx * self.ang[ju].cos() + dy * self.ang[ju].sin()) / d < 0.1 { return; }
        let prob = if self.divs[self.div[ju] as usize].order == WALL {
            0.92
        } else if !self.gear_of(ju).has_shield {
            0.3
        } else {
            0.5
        };
        if self.rnd() < prob {
            self.target[ju] = i as i32;
            let bt = 0.4 + self.rnd() * 0.5;
            self.set_state(ju, BLOCK, bt);
        }
    }

    fn strike(&mut self, i: usize) -> bool {
        let k = self.gear_of(i).melee;
        let reach = k.reach;
        let max_hits = k.hits;
        let ca = self.ang[i].cos();
        let sa = self.ang[i].sin();
        let far = reach + 9.0;
        let xi = self.x[i];
        let yi = self.y[i];
        let ti = self.team[i];
        let gw = self.gw as i32;
        let gh = self.gh as i32;
        let x0 = 0.max(((xi - far) / CFG_CELL) as i32);
        let x1 = (gw - 1).min(((xi + far) / CFG_CELL) as i32);
        let y0 = 0.max(((yi - far) / CFG_CELL) as i32);
        let y1 = (gh - 1).min(((yi + far) / CFG_CELL) as i32);
        let mut hits = 0i32;
        let mut best = -1i32;
        let mut bd = 1e9f32;
        let mut blocked = false;

        if max_hits > 1 {
            let mut targets = [0usize; 8];
            let mut dirs = [(0.0f32, 0.0f32); 8];
            let mut nt = 0usize;
            for j in y0..=y1 {
                for cx in x0..=x1 {
                    let c = (j * gw + cx) as usize;
                    for q in self.cell_start[c]..self.cell_start[c + 1] {
                        let o = self.items[q as usize] as usize;
                        if self.team[o] == ti || self.alive[o] == 0 { continue; }
                        let dx = self.x[o] - xi;
                        let dy = self.y[o] - yi;
                        let d = (dx * dx + dy * dy).sqrt().max(0.001);
                        let nx = dx / d;
                        let ny = dy / d;
                        if d > reach + self.extent(o, nx, ny) - CFG_RADIUS || nx * ca + ny * sa < k.arc { continue; }
                        if hits < max_hits && nt < 8 {
                            targets[nt] = o;
                            dirs[nt] = (nx, ny);
                            nt += 1;
                        }
                        hits += 1;
                    }
                }
            }
            for idx in 0..nt {
                blocked = self.hit(i as i32, targets[idx], dirs[idx].0, dirs[idx].1, MELEE, 1.0) || blocked;
            }
        } else {
            for j in y0..=y1 {
                for cx in x0..=x1 {
                    let c = (j * gw + cx) as usize;
                    for q in self.cell_start[c]..self.cell_start[c + 1] {
                        let o = self.items[q as usize] as usize;
                        if self.team[o] == ti || self.alive[o] == 0 { continue; }
                        let dx = self.x[o] - xi;
                        let dy = self.y[o] - yi;
                        let d = (dx * dx + dy * dy).sqrt().max(0.001);
                        let nx = dx / d;
                        let ny = dy / d;
                        if d > reach + self.extent(o, nx, ny) - CFG_RADIUS || nx * ca + ny * sa < k.arc { continue; }
                        if d < bd {
                            bd = d;
                            best = o as i32;
                        }
                    }
                }
            }
            if best >= 0 {
                let bu = best as usize;
                blocked = self.hit(i as i32, bu, (self.x[bu] - xi) / bd, (self.y[bu] - yi) / bd, MELEE, 1.0);
            }
        }
        blocked
    }

    fn hit(&mut self, a: i32, v: usize, dx: f32, dy: f32, mtype: u8, power: f32) -> bool {
        let facing = -(dx * self.ang[v].cos() + dy * self.ang[v].sin());
        let hero_a = a >= 0 && a == self.hero;
        let hero_v = v as i32 == self.hero;
        let vg = self.gear_of(v);
        let d_order = self.divs[self.div[v] as usize].order;
        let shot = missile_spec(mtype);
        let kick = if mtype == IMPACT {
            170.0 * power
        } else if let Some(s) = shot {
            s.kick
        } else if hero_a {
            90.0
        } else {
            38.0
        };
        self.last_hit[v] = self.time;
        let can_block = facing > vg.block_cos && (vg.stops_missiles || mtype == MELEE);
        if can_block && mtype != MELEE && !hero_v && self.state[v] == IDLE && self.stam[v] > 15.0 {
            let p = if d_order == WALL { 0.92 } else { 0.4 };
            if self.rnd() < p {
                self.set_state(v, BLOCK, 0.5);
            }
        }
        if can_block && self.state[v] == BLOCK {
            let wall = if !hero_v && d_order == WALL { 2.4 } else { 1.0 };
            let wgt = if let Some(s) = shot { s.weight } else if mtype == IMPACT { 1.8 } else { 1.0 };
            self.stam[v] -= vg.block_cost * if hero_a { 2.0 } else { 1.0 } * wall * wgt;
            self.vx[v] += dx * kick * 0.6 / self.mass[v];
            self.vy[v] += dy * kick * 0.6 / self.mass[v];
            self.flash[v] = -1.0;
            let ex = self.x[v] - dx * 6.0;
            let ey = self.y[v] - dy * 6.0;
            let tv = self.team[v];
            if self.stam[v] <= 0.0 {
                self.stam[v] = 12.0;
                self.set_state(v, STAGGER, CFG_STAGGER);
                self.emit(EV_BREAK, ex, ey, tv);
            } else {
                self.emit(EV_BLOCK, ex, ey, tv);
            }
            return true;
        }
        let mut dmg: f32;
        let pierce: f32;
        if let Some(s) = shot {
            dmg = (s.dmg + self.rnd() * s.vary) * power;
            pierce = s.pierce;
        } else if mtype == IMPACT {
            let str_mul = self.str_stat[a as usize] / 10.0;
            dmg = power * self.gear_of(a as usize).impact * str_mul * if hero_v { 0.67 } else { 1.0 };
            pierce = 0.0;
        } else {
            let w = self.gear_of(a as usize).melee;
            let ah = if w.anti_horse > 0.0 && vg.mounted { w.anti_horse } else { 1.0 };
            let str_mul = self.str_stat[a as usize] / 10.0;
            dmg = (w.dmg + self.rnd() * w.vary) * ah * str_mul;
            pierce = w.pierce;
        }
        let taken = if shot.is_some() { vg.vs_missile } else { vg.vs_melee };
        dmg *= taken + (1.0 - taken) * pierce;
        if !hero_v && !vg.mounted && !vg.ranged.map(|r| r.long).unwrap_or(false) && facing > 0.2 && d_order != CHARGE {
            let dv = self.divs[self.div[v] as usize];
            if (dv.ax + self.slot_x[v] - self.x[v]).abs() + (dv.ay + self.slot_y[v] - self.y[v]).abs() < 40.0 {
                dmg *= CFG_BRACED;
            }
        }
        if facing < -0.3 { dmg *= 1.5; }
        if self.state[v] == STAGGER { dmg *= 1.3; }
        if self.hurt(v, dmg, dx, dy, kick) {
            if hero_a || a == -2 {
                self.hero_kills += 1;
            }
        } else if self.state[v] != STAGGER && (hero_a || mtype == IMPACT) {
            let st = if hero_a { 0.22 } else if hero_v { 0.25 } else { 0.5 };
            self.set_state(v, STAGGER, st);
        }
        false
    }

    fn hurt(&mut self, v: usize, dmg: f32, dx: f32, dy: f32, kick: f32) -> bool {
        self.hp[v] -= dmg;
        self.flash[v] = 1.0;
        self.last_hit[v] = self.time;
        self.vx[v] += dx * kick / self.mass[v];
        self.vy[v] += dy * kick / self.mass[v];
        self.emit(EV_HIT, self.x[v], self.y[v], self.team[v]);
        if self.hp[v] > 0.0 { return false; }
        self.alive[v] = 0;
        self.count[self.team[v] as usize] -= 1;
        self.dead.push(v as i32);
        self.emit(EV_DEATH, self.x[v], self.y[v], self.team[v]);
        if v as i32 == self.hero {
            self.hero = -1;
            self.hero_timer = 1.6;
        }
        true
    }

    fn impact(&mut self, i: usize, v: usize, dx: f32, dy: f32, speed: f32) {
        let power = (speed / 120.0).min(1.1);
        let facing = -(dx * self.ang[v].cos() + dy * self.ang[v].sin());
        let anti = self.gear_of(v).melee.anti_horse;
        let keep = if anti > 0.0 && facing > 0.4 && self.state[v] != STAGGER {
            if self.hurt(v, 16.0 * power, dx, dy, 60.0 * power) && i as i32 == self.hero {
                self.hero_kills += 1;
            }
            let vm = self.gear_of(i).vs_melee;
            self.hurt(i, 105.0 * power * vm, -dx, -dy, 0.0);
            0.15
        } else if self.hit(i as i32, v, dx, dy, IMPACT, power) {
            0.45
        } else {
            0.8
        };
        self.vx[i] *= keep;
        self.vy[i] *= keep;
    }

    // ---------- missiles ----------
    fn launch(&mut self, i: usize) {
        let rg = match self.gear_of(i).ranged {
            Some(r) => r,
            None => return,
        };
        let mut t = self.aim[i];
        if t < 0 || self.alive[t as usize] == 0 {
            t = if rg.long { self.find_shot(i) } else { self.target[i] };
        }
        if t < 0 || self.alive[t as usize] == 0 || self.m_n >= self.m_cap { return; }
        let tu = t as usize;
        let spec = match missile_spec(rg.mtype) {
            Some(s) => s,
            None => return,
        };
        let sp = spec.speed;
        let mut dur = ((self.x[tu] - self.x[i]).hypot(self.y[tu] - self.y[i])) / sp;
        let s = (2.0 + dur * sp * spec.scatter) * self.rnd().sqrt();
        let a = self.rnd() * TWO_PI;
        let dx = self.x[tu] + self.vx[tu] * dur + a.cos() * s - self.x[i];
        let dy = self.y[tu] + self.vy[tu] * dur + a.sin() * s - self.y[i];
        let mut d = (dx * dx + dy * dy).sqrt();
        if d == 0.0 { d = 1.0; }
        dur = 0.05f32.max(d / sp);
        let k = self.m_n;
        self.m_n += 1;
        self.m_x[k] = self.x[i];
        self.m_y[k] = self.y[i];
        self.m_vx[k] = dx / dur;
        self.m_vy[k] = dy / dur;
        self.m_life[k] = dur;
        self.m_dur[k] = dur;
        self.m_type[k] = rg.mtype;
        self.m_team[k] = self.team[i];
        self.m_own[k] = 0;
        self.m_power[k] = self.str_stat[i] / 10.0;
        self.ammo[i] = self.ammo[i].saturating_sub(1);
    }

    fn launch_hero(&mut self, i: usize) {
        let rg = match self.gear.ranged {
            Some(r) => r,
            None => return,
        };
        if self.m_n >= self.m_cap || self.ammo[i] < 1 { return; }
        let (lx, ly) = self.landing(self.input.tx, self.input.ty);
        let d0 = (lx - self.x[i]).hypot(ly - self.y[i]);
        let s = (1.0 + d0 * 0.012) * self.rnd().sqrt();
        let a = self.rnd() * TWO_PI;
        let dx = lx + a.cos() * s - self.x[i];
        let dy = ly + a.sin() * s - self.y[i];
        let mut d = (dx * dx + dy * dy).sqrt();
        if d == 0.0 { d = 1.0; }
        let dur = 0.05f32.max(d / rg.speed);
        let k = self.m_n;
        self.m_n += 1;
        self.m_x[k] = self.x[i];
        self.m_y[k] = self.y[i];
        self.m_vx[k] = dx / dur;
        self.m_vy[k] = dy / dur;
        self.m_life[k] = dur;
        self.m_dur[k] = dur;
        self.m_type[k] = rg.mtype;
        self.m_team[k] = self.team[i];
        self.m_own[k] = 1;
        self.m_power[k] = rg.power * (self.str_stat[i] / 10.0);
        self.ammo[i] -= 1;
    }

    fn step_missiles(&mut self, dt: f32) {
        let gw = self.gw as i32;
        let gh = self.gh as i32;
        let mut k = 0usize;
        while k < self.m_n {
            self.m_x[k] += self.m_vx[k] * dt;
            self.m_y[k] += self.m_vy[k] * dt;
            self.m_life[k] -= dt;
            if self.m_life[k] > 0.0 {
                k += 1;
                continue;
            }
            let mx = self.m_x[k];
            let my = self.m_y[k];
            let gx = (mx / CFG_CELL) as i32;
            let gy = (my / CFG_CELL) as i32;
            let own = self.m_own[k] != 0;
            let mteam = self.m_team[k];
            let mut best = -1i32;
            let mut bd = if own { 5.0f32 } else { 3.0f32 };
            for j in 0.max(gy - 1)..=(gh - 1).min(gy + 1) {
                for c in 0.max(gx - 1)..=(gw - 1).min(gx + 1) {
                    let cell = (j * gw + c) as usize;
                    for q in self.cell_start[cell]..self.cell_start[cell + 1] {
                        let o = self.items[q as usize] as usize;
                        if self.team[o] == mteam || self.alive[o] == 0 { continue; }
                        let mut dx = mx - self.x[o];
                        let mut dy = my - self.y[o];
                        let ho = self.half[o];
                        if ho != 0.0 {
                            let l = clamp_f(dx * self.head_x[o] + dy * self.head_y[o], -ho, ho);
                            dx -= self.head_x[o] * l;
                            dy -= self.head_y[o] * l;
                        }
                        let d = (dx * dx + dy * dy).sqrt() - self.rad[o];
                        if d < bd {
                            bd = d;
                            best = o as i32;
                        }
                    }
                }
            }
            if best >= 0 {
                let mut l = (self.m_vx[k] * self.m_vx[k] + self.m_vy[k] * self.m_vy[k]).sqrt();
                if l == 0.0 { l = 1.0; }
                let mtype = self.m_type[k];
                let att = if own { -2 } else { -1 };
                self.hit(att, best as usize, self.m_vx[k] / l, self.m_vy[k] / l, mtype, self.m_power[k]);
            }
            self.m_n -= 1;
            let e = self.m_n;
            self.m_x[k] = self.m_x[e];
            self.m_y[k] = self.m_y[e];
            self.m_vx[k] = self.m_vx[e];
            self.m_vy[k] = self.m_vy[e];
            self.m_life[k] = self.m_life[e];
            self.m_dur[k] = self.m_dur[e];
            self.m_type[k] = self.m_type[e];
            self.m_team[k] = self.m_team[e];
            self.m_own[k] = self.m_own[e];
            self.m_power[k] = self.m_power[e];
        }
    }

    // ---------- per-actor update ----------
    #[inline]
    fn turn(&mut self, i: usize, a: f32, rate: f32) {
        let mut d = a - self.ang[i];
        d -= (d / TWO_PI).round() * TWO_PI;
        self.ang[i] += if d > rate { rate } else if d < -rate { -rate } else { d };
    }

    fn run_state(&mut self, i: usize, dt: f32, hero: bool) -> f32 {
        let s = self.state[i];
        let g = self.gear_of(i);
        let cav = g.mounted;
        if self.flash[i] > 0.0 {
            self.flash[i] = 0.0f32.max(self.flash[i] - dt * 6.0);
        } else if self.flash[i] < 0.0 {
            self.flash[i] = 0.0f32.min(self.flash[i] + dt * 6.0);
        }
        if self.cd[i] > 0.0 { self.cd[i] -= dt; }
        let end_mul = self.end_stat[i] / 10.0;
        let agi_mul = self.agi_stat[i] / 10.0;
        if s == IDLE || s == BLOCK {
            let rate = if s == BLOCK { CFG_BLOCK_REGEN } else { CFG_REGEN };
            let hm = if hero { 1.7 } else { 1.0 };
            self.stam[i] = self.max_stam[i].min(self.stam[i] + dt * rate * hm * g.regen * end_mul);
        } else if hero && s != STAGGER {
            self.stam[i] = self.max_stam[i].min(self.stam[i] + dt * 12.0 * self.gear.regen * end_mul);
        }
        if s == IDLE { return 1.0; }
        self.timer[i] -= dt;
        if s == BLOCK {
            if self.timer[i] <= 0.0 { self.set_state(i, IDLE, 0.0); }
            return if cav { 0.8 } else { 0.45 };
        }
        if s == WINDUP {
            if self.timer[i] <= 0.0 {
                let b = self.strike(i);
                self.set_state(i, STRIKE, CFG_STRIKE);
                self.cd[i] = if b { 0.25 } else { 0.0 };
            }
            return if cav { 1.0 } else if hero { 0.7 } else { 0.35 };
        }
        if s == STRIKE {
            if self.timer[i] <= 0.0 {
                let rec = (g.melee.recover + self.cd[i].max(0.0)) / agi_mul;
                self.set_state(i, RECOVER, rec);
            }
            return if cav { 1.0 } else if hero { 0.7 } else { 0.3 };
        }
        if s == RECOVER {
            if self.timer[i] <= 0.0 {
                self.set_state(i, IDLE, 0.0);
                self.cd[i] = if hero { 0.0 } else { (0.15 + self.rnd() * 0.65) / agi_mul };
            }
            return if cav { 1.0 } else if hero { 0.8 } else { 0.5 };
        }
        if s == SHOOT {
            let rg = g.ranged.unwrap();
            if hero {
                if self.timer[i] <= 0.0 {
                    self.launch_hero(i);
                    self.set_state(i, IDLE, 0.0);
                    self.cd[i] = rg.rest / agi_mul;
                }
                return if cav { 1.0 } else { 0.55 };
            }
            if self.timer[i] <= 0.0 {
                self.launch(i);
                self.set_state(i, IDLE, 0.0);
                self.cd[i] = (rg.rest + self.rnd() * rg.vary) / agi_mul;
            }
            return if rg.long { 0.1 } else { 0.4 };
        }
        if self.timer[i] <= 0.0 { self.set_state(i, IDLE, 0.0); }
        0.0
    }

    fn step_hero(&mut self, i: usize, dt: f32) {
        let inp = self.input;
        let g = self.gear;
        let mounted = g.mounted;
        let mut mul = self.run_state(i, dt, true);
        if self.state[i] != STAGGER { self.ang[i] = inp.aim; }
        if inp.block {
            if self.state[i] == SHOOT { self.set_state(i, IDLE, 0.0); }
            if self.state[i] == IDLE || self.state[i] == BLOCK {
                self.set_state(i, BLOCK, 0.05);
                mul = if mounted { 0.8 } else { 0.45 };
            }
        } else if self.state[i] == BLOCK {
            self.set_state(i, IDLE, 0.0);
        }
        if inp.attack && self.state[i] == IDLE {
            let mut shoot = self.ammo[i] > 0;
            if shoot {
                let t = self.find_target(i, 30.0);
                if t >= 0 {
                    let tu = t as usize;
                    let dx = self.x[tu] - self.x[i];
                    let dy = self.y[tu] - self.y[i];
                    let mut d = (dx * dx + dy * dy).sqrt();
                    if d == 0.0 { d = 1.0; }
                    let nx = dx / d;
                    let ny = dy / d;
                    if d < SIDEARM.reach + self.extent(tu, nx, ny) - CFG_RADIUS
                        && (nx * inp.aim.cos() + ny * inp.aim.sin()) > SIDEARM.arc
                    {
                        shoot = false;
                    }
                }
            }
            if shoot {
                if self.cd[i] <= 0.0 {
                    self.set_state(i, SHOOT, g.ranged.unwrap().draw / (self.agi_stat[i] / 10.0));
                }
            } else if self.stam[i] >= g.melee.cost {
                self.begin_attack(i);
            }
        }
        if self.time - self.last_hit[i] > 4.0 {
            self.hp[i] = self.max_hp[i].min(self.hp[i] + 17.0 * dt);
        }
        let l = inp.mx.hypot(inp.my);
        let k = (if mounted { 3.2 } else { 14.0 } * dt).min(1.0);
        let sp = g.speed * mul / if l > 1.0 { l } else { 1.0 };
        self.vx[i] += (inp.mx * sp - self.vx[i]) * k;
        self.vy[i] += (inp.my * sp - self.vy[i]) * k;
        if !mounted { return; }
        let speed = self.vx[i].hypot(self.vy[i]);
        if speed > 12.0 {
            let mut d = self.vy[i].atan2(self.vx[i]) - self.hero_ride;
            d -= (d / TWO_PI).round() * TWO_PI;
            self.hero_ride += d * (9.0 * dt).min(1.0);
        }
        if self.bump[i] > 0.0 { self.bump[i] -= dt; return; }
        if speed < 60.0 || self.state[i] == STAGGER { return; }
        let t = self.find_target(i, 30.0);
        if t < 0 { return; }
        let tu = t as usize;
        let dx = self.x[tu] - self.x[i];
        let dy = self.y[tu] - self.y[i];
        let d = (dx * dx + dy * dy).sqrt().max(0.001);
        let nx = dx / d;
        let ny = dy / d;
        if d < self.extent(i, nx, ny) + self.extent(tu, nx, ny) + 3.0
            && (self.vx[i] * dx + self.vy[i] * dy) / (speed * d) > 0.6
        {
            self.bump[i] = 0.12;
            self.impact(i, tu, nx, ny, speed);
        }
    }

    fn step_soldier(&mut self, i: usize, dt: f32) {
        let mul = self.run_state(i, dt, false);
        let dv = self.divs[self.div[i] as usize];
        let order = dv.order;
        let g = self.gear_of(i);
        let rg = g.ranged;
        let cav = g.mounted;
        let armed = self.ammo[i] > 0;
        let archer = armed && rg.map(|r| r.long).unwrap_or(false);
        let thrower = armed && !rg.map(|r| r.long).unwrap_or(true);
        let mut t = self.target[i];
        if (t >= 0 && self.alive[t as usize] == 0) || (((i >> 1) + self.tick as usize) % 10 == 0) {
            let sight = if thrower { rg.unwrap().range } else { CFG_SIGHT };
            t = self.find_target(i, sight);
            self.target[i] = t;
        }
        let mut wx = 0.0f32;
        let mut wy = 0.0f32;
        let mut face = self.ang[i];
        let mut dist = 1e9f32;
        let mut dx = 0.0f32;
        let mut dy = 0.0f32;
        let reach = if t >= 0 {
            let tu = t as usize;
            dx = self.x[tu] - self.x[i];
            dy = self.y[tu] - self.y[i];
            dist = (dx * dx + dy * dy).sqrt().max(0.001);
            face = dy.atan2(dx);
            g.engage + self.extent(tu, dx / dist, dy / dist) - CFG_RADIUS
        } else {
            0.0
        };
        let speed = if cav { self.vx[i].hypot(self.vy[i]) } else { 0.0 };
        let mut accel = if cav { 2.2 } else { 9.0 };

        if order == CHARGE {
            if self.ride_out[i] > 0.0 {
                self.ride_out[i] -= dt;
                if t >= 0 {
                    self.ride_x[i] = -dx / dist;
                    self.ride_y[i] = -dy / dist;
                }
                wx = self.ride_x[i];
                wy = self.ride_y[i];
            } else if cav && !archer && dv.ride > 0.0 && dist > 34.0 {
                let ax = dv.rx + self.slot_x[i] * 0.6 - self.x[i];
                let ay = dv.ry + self.slot_y[i] * 0.6 - self.y[i];
                let mut l = ax.hypot(ay);
                if l == 0.0 { l = 1.0; }
                wx = ax / l;
                wy = ay / l;
            } else if t >= 0 && (!archer || dist < CFG_SHY) {
                if dist > reach - 2.0 {
                    wx = dx / dist;
                    wy = dy / dist;
                }
                if cav && speed < 45.0 && dist < reach + 8.0 {
                    self.pinned[i] += dt;
                    if self.pinned[i] > 2.0 {
                        self.pinned[i] = 0.0;
                        self.ride_out[i] = 1.6 + self.rnd() * 0.8;
                    }
                }
            } else {
                let tm = self.team[i] as usize;
                let cx = clamp_i((self.x[i] / CFG_COARSE) as i32, 0, self.cw as i32 - 1);
                let cy = clamp_i((self.y[i] / CFG_COARSE) as i32, 0, self.ch as i32 - 1);
                let gc = self.goal[tm][(cy * self.cw as i32 + cx) as usize];
                if gc >= 0 {
                    let e = 1 - tm;
                    let ax = self.c_x[e][gc as usize] - self.x[i];
                    let ay = self.c_y[e][gc as usize] - self.y[i];
                    let mut l = ax.hypot(ay);
                    if l == 0.0 { l = 1.0; }
                    if !archer || l > rg.unwrap().range * 0.8 {
                        wx = ax / l;
                        wy = ay / l;
                    }
                    face = ay.atan2(ax);
                }
            }
        } else {
            self.ride_out[i] = 0.0;
            let sx = clamp_f(dv.ax + self.slot_x[i], 6.0, self.width - 6.0) - self.x[i];
            let sy = clamp_f(dv.ay + self.slot_y[i], 6.0, self.height - 6.0) - self.y[i];
            let sd = sx.hypot(sy);
            let leash = if order == WALL { 22.0 } else if cav { 110.0 } else if archer { 30.0 } else { 80.0 };
            let chase = if order == WALL { 34.0 } else if archer { CFG_SHY } else { 60.0 };
            if t >= 0 && dist < chase && sd < leash {
                if dist > reach - 2.0 { wx = dx / dist; wy = dy / dist; }
            } else if sd > 2.0 {
                let k = (sd / if cav { 50.0 } else { 10.0 }).min(1.0);
                wx = sx / sd * k;
                wy = sy / sd * k;
                if cav && sd < 90.0 { accel = 5.0; }
                if sd > 14.0 && dist > 30.0 { face = sy.atan2(sx); }
            }
            if t < 0 && sd <= 14.0 { face = dv.fy.atan2(dv.fx); }
            if order == WALL && !archer && self.state[i] == IDLE && dist < 58.0 && sd < 20.0 && self.cd[i] > 0.0 && self.stam[i] > 8.0 {
                self.set_state(i, BLOCK, 0.3);
            }
        }

        // Missiles
        if self.state[i] == SHOOT {
            if dist < CFG_SHY {
                self.set_state(i, IDLE, 0.0);
            } else if self.aim[i] >= 0 {
                let au = self.aim[i] as usize;
                if self.alive[au] != 0 {
                    face = (self.y[au] - self.y[i]).atan2(self.x[au] - self.x[i]);
                }
            }
        } else if self.state[i] == IDLE && self.cd[i] <= 0.0 && dist > CFG_SHY {
            let a = if thrower {
                t
            } else if archer && ((i + self.tick as usize) % 6 < 2) {
                self.find_shot(i)
            } else {
                -1
            };
            if a >= 0 {
                self.aim[i] = a;
                self.set_state(i, SHOOT, rg.unwrap().draw / (self.agi_stat[i] / 10.0));
            }
        }

        if cav {
            if speed > 40.0 { face = self.vy[i].atan2(self.vx[i]); }
            if self.bump[i] > 0.0 {
                self.bump[i] -= dt;
            } else if speed > 60.0 && t >= 0 && self.state[i] != STAGGER {
                let tu = t as usize;
                let nx = dx / dist;
                let ny = dy / dist;
                if dist < self.extent(i, nx, ny) + self.extent(tu, nx, ny) + 3.0
                    && (self.vx[i] * dx + self.vy[i] * dy) / (speed * dist) > 0.6
                {
                    self.bump[i] = 0.14;
                    self.impact(i, tu, nx, ny, speed);
                    if self.alive[i] == 0 { return; }
                    if self.alive[tu] == 0 { self.target[i] = -1; return; }
                }
            }
        }

        // Slide along front contact
        let against = self.push_x[i] * wx + self.push_y[i] * wy;
        if against < -0.12 {
            let side = if ((i >> 1) & 1) != 0 { 0.55 } else { -0.55 };
            let keep = if cav { 0.75 } else { 0.3 };
            let ox = wx;
            wx = wx * keep - wy * side;
            wy = wy * keep + ox * side;
        }

        let turn_rate = if self.state[i] == WINDUP { 2.0 } else if self.state[i] == STAGGER { 0.0 } else if cav { 5.0 } else { 8.0 };
        self.turn(i, face, turn_rate * dt);

        if (self.state[i] == IDLE || (self.state[i] == BLOCK && order == WALL))
            && self.cd[i] <= 0.0 && dist < reach && self.stam[i] > 24.0 && t >= 0
        {
            let arc_need = if cav { 0.4 } else { 0.85f32.max(g.melee.arc) };
            if (dx * self.ang[i].cos() + dy * self.ang[i].sin()) / dist > arc_need {
                let tu = t as usize;
                let guarded = self.state[tu] == BLOCK
                    && -(dx * self.ang[tu].cos() + dy * self.ang[tu].sin()) / dist > CFG_BLOCK_COS;
                if order == WALL && self.rnd() < 0.3 {
                    self.cd[i] = 0.4;
                } else if guarded && self.rnd() < 0.5 {
                    self.cd[i] = 0.25;
                } else {
                    self.begin_attack(i);
                }
            }
        }
        let k = (accel * dt).min(1.0);
        let sp = g.speed * mul;
        self.vx[i] += (wx * sp - self.vx[i]) * k;
        self.vy[i] += (wy * sp - self.vy[i]) * k;
    }

    // ---------- collisions ----------
    #[inline]
    fn add_pair(&mut self, a: usize, b: usize) {
        let dx = self.x[b] - self.x[a];
        let dy = self.y[b] - self.y[a];
        let r = self.rad[a] + self.rad[b] + self.half[a] + self.half[b] + 1.5;
        if dx * dx + dy * dy >= r * r { return; }
        if self.n_con == self.con_a.len() {
            let new_len = self.con_a.len() * 2;
            self.con_a.resize(new_len, 0);
            self.con_b.resize(new_len, 0);
        }
        self.con_a[self.n_con] = a as i32;
        self.con_b[self.n_con] = b as i32;
        self.n_con += 1;
    }

    fn find_contacts(&mut self) {
        self.n_con = 0;
        let gw = self.gw;
        let gh = self.gh;
        for j in 0..gh {
            for k in 0..gw {
                let c = j * gw + k;
                let s = self.cell_start[c];
                let e = self.cell_start[c + 1];
                for p in s..e {
                    let a = self.items[p as usize] as usize;
                    if self.alive[a] == 0 { continue; }
                    if self.half[a] != 0.0 {
                        let k0 = k.saturating_sub(2);
                        let k1 = (gw - 1).min(k + 2);
                        let j1 = (gh - 1).min(j + 2);
                        for v in j.saturating_sub(2)..=j1 {
                            let from = self.cell_start[v * gw + k0];
                            let to = self.cell_start[v * gw + k1 + 1];
                            for q in from..to {
                                let o = self.items[q as usize] as usize;
                                if self.alive[o] != 0 && (self.half[o] == 0.0 || o > a) {
                                    self.add_pair(a, o);
                                }
                            }
                        }
                        continue;
                    }
                    let q_end = if k + 1 < gw { self.cell_start[c + 2] } else { e };
                    for q in (p + 1)..q_end {
                        let o = self.items[q as usize] as usize;
                        if self.alive[o] != 0 && self.half[o] == 0.0 {
                            self.add_pair(a, o);
                        }
                    }
                    if j + 1 < gh {
                        let from = c + gw - if k > 0 { 1 } else { 0 };
                        let to = c + gw + if k + 1 < gw { 1 } else { 0 };
                        for q in self.cell_start[from]..self.cell_start[to + 1] {
                            let o = self.items[q as usize] as usize;
                            if self.alive[o] != 0 && self.half[o] == 0.0 {
                                self.add_pair(a, o);
                            }
                        }
                    }
                }
            }
        }
    }

    #[inline]
    fn solve_pair(&mut self, a: usize, b: usize) {
        let mut dx = self.x[b] - self.x[a];
        let mut dy = self.y[b] - self.y[a];
        let la = self.half[a];
        let lb = self.half[b];
        let min = self.rad[a] + self.rad[b];
        if la != 0.0 || lb != 0.0 {
            let ax = self.head_x[a];
            let ay = self.head_y[a];
            let bx = self.head_x[b];
            let by = self.head_y[b];
            let da = dx * ax + dy * ay;
            let db = dx * bx + dy * by;
            let mut u = 0.0f32;
            let mut v = 0.0f32;
            if la != 0.0 && lb != 0.0 {
                let c = ax * bx + ay * by;
                let den = 1.0 - c * c;
                u = if den > 0.01 { clamp_f((da - c * db) / den, -la, la) } else { clamp_f(da * 0.5, -la, la) };
                v = clamp_f(u * c - db, -lb, lb);
                u = clamp_f(da + v * c, -la, la);
            } else if la != 0.0 {
                u = clamp_f(da, -la, la);
            } else {
                v = clamp_f(-db, -lb, lb);
            }
            let cx = dx;
            let cy = dy;
            dx += bx * v - ax * u;
            dy += by * v - ay * u;
            if dx * dx + dy * dy < 0.01 {
                dx = cx * 0.05;
                dy = cy * 0.05;
            }
        }
        let d2 = dx * dx + dy * dy;
        if d2 >= min * min { return; }
        let mut d = d2.sqrt();
        if d < 0.001 {
            let r = (a as f32 * 2.399 + b as f32) % 6.283;
            dx = r.cos();
            dy = r.sin();
            d = 1.0;
        }
        let wa = self.inv_mass[a];
        let wb = self.inv_mass[b];
        let w = wa + wb;
        let overlap = if d2 < 1e-6 { min } else { min - d };
        let o = overlap * 0.8 / (w * d);
        let oa = o * wa;
        let ob = o * wb;
        self.x[a] -= dx * oa;
        self.y[a] -= dy * oa;
        self.x[b] += dx * ob;
        self.y[b] += dy * ob;
    }

    fn collide(&mut self, dt: f32) {
        for q in 0..self.n_live {
            let i = self.live[q] as usize;
            self.start_x[i] = self.x[i];
            self.start_y[i] = self.y[i];
            let br = if self.state[i] == BLOCK { 0.6 } else { 1.0 };
            self.inv_mass[i] = br / self.mass[i];
            if self.half[i] != 0.0 {
                let a = if i as i32 == self.hero { self.hero_ride } else { self.ang[i] };
                self.head_x[i] = a.cos();
                self.head_y[i] = a.sin();
            }
        }
        self.find_contacts();
        for n in 0..CFG_SOLVES {
            if ((n as u32 + self.tick) & 1) != 0 {
                for c in 0..self.n_con {
                    let a = self.con_a[c] as usize;
                    let b = self.con_b[c] as usize;
                    self.solve_pair(a, b);
                }
            } else {
                for c in (0..self.n_con).rev() {
                    let a = self.con_a[c] as usize;
                    let b = self.con_b[c] as usize;
                    self.solve_pair(a, b);
                }
            }
        }
        let w_world = self.width;
        let h_world = self.height;
        for q in 0..self.n_live {
            let i = self.live[q] as usize;
            let edge = self.rad[i] + self.half[i] + 1.0;
            let ox = clamp_f(self.x[i] - self.start_x[i], -3.0, 3.0);
            let oy = clamp_f(self.y[i] - self.start_y[i], -3.0, 3.0);
            let l = ox.hypot(oy);
            self.x[i] = clamp_f(self.start_x[i] + ox, edge, w_world - edge);
            self.y[i] = clamp_f(self.start_y[i] + oy, edge, h_world - edge);
            self.push_x[i] = ox;
            self.push_y[i] = oy;
            if l > 0.02 {
                let into = (self.vx[i] * ox + self.vy[i] * oy) / l;
                if into < 0.0 {
                    let k = (-into).min(l / dt) / l;
                    self.vx[i] += ox * k;
                    self.vy[i] += oy * k;
                }
            }
        }
    }

    // ---------- army AI ----------
    fn commander(&mut self, t: usize) {
        let dir = if t == 0 { 1.0 } else { -1.0 };
        let start = if t == 0 { self.n_blue } else { self.n_red } as f32;
        let w = self.width;
        let h = self.height;
        if self.stage[t] == 0 {
            self.stage[t] = 1;
            if self.plans[t] == 0 {
                self.command(t, 7, CHARGE, 0.0, 0.0);
            } else if self.plans[t] == 1 {
                self.command(t, if t == 0 { 1 } else { 4 }, MOVE, w * 0.5 + dir * 40.0, h * 0.1);
                self.command(t, if t == 0 { 4 } else { 1 }, MOVE, w * 0.5 + dir * 40.0, h * 0.9);
                self.command(t, 2, MOVE, w * 0.5 - dir * 60.0, h * 0.5);
            } else {
                self.command(t, 5, CHARGE, 0.0, 0.0);
                self.command(t, 2, MOVE, w * 0.5 - dir * 90.0, h * 0.5);
            }
            self.command(t, 8, CHARGE, 0.0, 0.0);
            if self.cav_plans[t] == 0 {
                self.command(t, 16, CHARGE, 0.0, 0.0);
            }
        } else if self.stage[t] == 1 && (self.time > 9.0 || (self.count[t] as f32) < start * 0.95) {
            self.stage[t] = 2;
            if self.plans[t] == 2 {
                self.command(t, 2, WALL, 0.0, 0.0);
            } else {
                self.command(t, 7, CHARGE, 0.0, 0.0);
            }
        } else if self.stage[t] == 2 && (self.time > 24.0 || (self.count[t] as f32) < start * 0.85) {
            self.stage[t] = 3;
            self.command(t, ALL_DIVS, CHARGE, 0.0, 0.0);
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.tick = self.tick.wrapping_add(1);
        if self.tick % 30 == 1 {
            self.commander(RED as usize);
            if self.opts_auto_blue {
                self.commander(BLUE as usize);
            }
        }
        if self.hero < 0 && self.opts_hero && self.count[BLUE as usize] > 0 {
            self.hero_timer -= dt;
            if self.hero_timer <= 0.0 {
                let mut best = -1i32;
                let mut bd = 1e18f32;
                for q in 0..self.n_live {
                    let i = self.live[q] as usize;
                    if self.team[i] != BLUE { continue; }
                    let a = self.x[i] - self.hero_x;
                    let b = self.y[i] - self.hero_y;
                    let penalty = if self.gear_of(i).mounted || self.div[i] > 2 { 1e9 } else { 0.0 };
                    let d = a * a + b * b + penalty;
                    if d < bd {
                        bd = d;
                        best = i as i32;
                    }
                }
                if best >= 0 {
                    self.make_hero(best as usize);
                    self.promotions += 1;
                }
            }
        }
        for d in &mut self.divs {
            if d.ride > 0.0 {
                d.ride -= dt;
                if (d.cx - d.rx).hypot(d.cy - d.ry) < 80.0 {
                    d.ride = 0.0;
                }
            }
        }
        for d in &mut self.divs {
            if d.order == FOLLOW {
                d.ax = self.hero_x + d.ox;
                d.ay = self.hero_y + d.oy;
            }
        }
        self.build_grid();
        if self.tick % 8 == 1 {
            self.update_field();
        }
        self.step_missiles(dt);
        let rev = self.rnd() < 0.5;
        let nl = self.n_live;
        for q in 0..nl {
            let idx = if rev { nl - 1 - q } else { q };
            let i = self.live[idx] as usize;
            if self.alive[i] == 0 { continue; }
            if i as i32 == self.hero {
                self.step_hero(i, dt);
            } else {
                self.step_soldier(i, dt);
            }
        }
        for q in 0..self.n_live {
            let i = self.live[q] as usize;
            self.px[i] = self.x[i];
            self.py[i] = self.y[i];
            self.x[i] += self.vx[i] * dt;
            self.y[i] += self.vy[i] * dt;
        }
        self.collide(dt);
        let mut w = 0usize;
        for q in 0..self.n_live {
            let i = self.live[q] as usize;
            if self.alive[i] != 0 {
                self.live[w] = i as i32;
                w += 1;
            }
        }
        self.n_live = w;
        if self.hero >= 0 {
            let h = self.hero as usize;
            self.hero_x = self.x[h];
            self.hero_y = self.y[h];
        }
        self.sync_divs();
    }
}
