//! Constants, equipment tables, unit pools, and gear builder.
//! Every numeric index matches the key order of `GEAR` in `index.html`.

pub const IDLE: u8 = 0;
pub const WINDUP: u8 = 1;
pub const STRIKE: u8 = 2;
pub const RECOVER: u8 = 3;
pub const BLOCK: u8 = 4;
pub const STAGGER: u8 = 5;
pub const SHOOT: u8 = 8;

pub const CHARGE: u8 = 0;
pub const HOLD: u8 = 1;
pub const FOLLOW: u8 = 2;
pub const MOVE: u8 = 3;
pub const WALL: u8 = 4;

pub const BLUE: u8 = 0;
pub const RED: u8 = 1;

pub const ARMS: u8 = 0;
pub const SPEAR: u8 = 1;
pub const THROW: u8 = 2;
pub const ARCHER: u8 = 3;
pub const CAV: u8 = 4;

pub const MELEE: u8 = 0;
pub const ARROW: u8 = 1;
pub const JAVELIN: u8 = 2;
pub const BOLT: u8 = 3;
pub const HATCHET: u8 = 4;
pub const IMPACT: u8 = 5;

pub const ND: usize = 5;
pub const ALL_DIVS: u32 = 31;

pub const EV_HIT: u8 = 0;
pub const EV_BLOCK: u8 = 1;
pub const EV_BREAK: u8 = 2;
pub const EV_DEATH: u8 = 3;
pub const EV_MAX: usize = 1024;

// CFG constants
pub const CFG_RADIUS: f32 = 5.0;
pub const CFG_HERO_RADIUS: f32 = 6.2;
pub const CFG_CELL: f32 = 13.0;
pub const CFG_COARSE: f32 = 80.0;
pub const CFG_SPACING: f32 = 13.0;
pub const CFG_SIGHT: f32 = 62.0;
pub const CFG_SHY: f32 = 26.0;
pub const CFG_HERO_HP: f32 = 750.0;
pub const CFG_STAMINA: f32 = 100.0;
pub const CFG_STRIKE: f32 = 0.12;
pub const CFG_STAGGER: f32 = 0.8;
pub const CFG_ATTACK_COST: f32 = 14.0;
pub const CFG_BLOCK_COST: f32 = 24.0;
pub const CFG_REGEN: f32 = 15.0;
pub const CFG_BLOCK_REGEN: f32 = 4.0;
pub const CFG_SOLVES: usize = 4;
pub const CFG_BRACED: f32 = 0.64;
pub const CFG_BLOCK_COS: f32 = 0.4;
pub const CFG_FRONTAGE_FACTOR: f32 = 2.0;

pub const NUM_WEAPONS: usize = 9;
pub const NUM_SHIELDS: usize = 5;
pub const NUM_ARMOURS: usize = 5;
pub const NUM_HELMETS: usize = 6;
pub const NUM_MOUNTS: usize = 4;
pub const NUM_CRESTS: usize = 7;

#[derive(Clone, Copy)]
pub struct MissileSpec {
    pub dmg: f32,
    pub vary: f32,
    pub pierce: f32,
    pub kick: f32,
    pub weight: f32,
    pub speed: f32,
    pub scatter: f32,
}

pub fn missile_spec(mtype: u8) -> Option<MissileSpec> {
    match mtype {
        ARROW => Some(MissileSpec { dmg: 26.0, vary: 14.0, pierce: 0.0, kick: 12.0, weight: 0.35, speed: 260.0, scatter: 0.045 }),
        JAVELIN => Some(MissileSpec { dmg: 46.0, vary: 22.0, pierce: 0.2, kick: 38.0, weight: 0.8, speed: 220.0, scatter: 0.045 }),
        BOLT => Some(MissileSpec { dmg: 46.0, vary: 18.0, pierce: 0.6, kick: 30.0, weight: 0.7, speed: 330.0, scatter: 0.035 }),
        HATCHET => Some(MissileSpec { dmg: 42.0, vary: 20.0, pierce: 0.0, kick: 45.0, weight: 1.1, speed: 200.0, scatter: 0.05 }),
        _ => None,
    }
}

#[derive(Clone, Copy)]
pub struct MeleeSpec {
    pub dmg: f32,
    pub vary: f32,
    pub reach: f32,
    pub arc: f32,
    pub hits: i32,
    pub windup: f32,
    pub recover: f32,
    pub cost: f32,
    pub anti_horse: f32,
    pub pierce: f32,
    pub troop: f32,
}

#[derive(Clone, Copy)]
pub struct DrillSpec {
    pub ammo: u8,
    pub range: f32,
    pub draw: f32,
    pub rest: f32,
    pub vary: f32,
}

#[derive(Clone, Copy)]
pub struct RangedWeaponSpec {
    pub mtype: u8,
    pub long: bool,
    pub ammo: u8,
    pub range: f32,
    pub draw: f32,
    pub rest: f32,
    pub speed: f32,
    pub power: f32,
    pub drill: DrillSpec,
}

#[derive(Clone, Copy)]
pub struct WeaponDef {
    pub melee: Option<MeleeSpec>,
    pub ranged: Option<RangedWeaponSpec>,
    pub two_handed: bool,
}

pub const WEAPONS: [WeaponDef; NUM_WEAPONS] = [
    // 0: sword
    WeaponDef {
        melee: Some(MeleeSpec { dmg: 54.0, vary: 34.0, reach: 23.0, arc: 0.55, hits: 4, windup: 0.16, recover: 0.18, cost: 9.0, anti_horse: 0.0, pierce: 0.0, troop: 0.48 }),
        ranged: None,
        two_handed: false,
    },
    // 1: mace
    WeaponDef {
        melee: Some(MeleeSpec { dmg: 50.0, vary: 26.0, reach: 22.0, arc: 0.55, hits: 3, windup: 0.18, recover: 0.21, cost: 10.0, anti_horse: 0.0, pierce: 0.65, troop: 0.45 }),
        ranged: None,
        two_handed: false,
    },
    // 2: spear
    WeaponDef {
        melee: Some(MeleeSpec { dmg: 56.0, vary: 30.0, reach: 33.0, arc: 0.88, hits: 2, windup: 0.19, recover: 0.22, cost: 9.0, anti_horse: 2.0, pierce: 0.0, troop: 0.4 }),
        ranged: None,
        two_handed: false,
    },
    // 3: halberd
    WeaponDef {
        melee: Some(MeleeSpec { dmg: 66.0, vary: 32.0, reach: 31.0, arc: 0.5, hits: 4, windup: 0.29, recover: 0.32, cost: 14.0, anti_horse: 1.6, pierce: 0.25, troop: 0.47 }),
        ranged: None,
        two_handed: true,
    },
    // 4: axe
    WeaponDef {
        melee: Some(MeleeSpec { dmg: 86.0, vary: 42.0, reach: 26.0, arc: 0.2, hits: 6, windup: 0.32, recover: 0.34, cost: 16.0, anti_horse: 0.0, pierce: 0.15, troop: 0.42 }),
        ranged: None,
        two_handed: true,
    },
    // 5: javelin
    WeaponDef {
        melee: None,
        ranged: Some(RangedWeaponSpec {
            mtype: JAVELIN, long: false, ammo: 12, range: 170.0, draw: 0.35, rest: 0.18, speed: 250.0, power: 1.8,
            drill: DrillSpec { ammo: 4, range: 100.0, draw: 0.5, rest: 0.9, vary: 1.4 },
        }),
        two_handed: false,
    },
    // 6: hatchet
    WeaponDef {
        melee: None,
        ranged: Some(RangedWeaponSpec {
            mtype: HATCHET, long: false, ammo: 16, range: 120.0, draw: 0.22, rest: 0.14, speed: 230.0, power: 1.8,
            drill: DrillSpec { ammo: 3, range: 80.0, draw: 0.4, rest: 0.8, vary: 1.2 },
        }),
        two_handed: false,
    },
    // 7: bow
    WeaponDef {
        melee: None,
        ranged: Some(RangedWeaponSpec {
            mtype: ARROW, long: true, ammo: 60, range: 430.0, draw: 0.42, rest: 0.18, speed: 340.0, power: 2.3,
            drill: DrillSpec { ammo: 30, range: 330.0, draw: 0.9, rest: 0.8, vary: 1.1 },
        }),
        two_handed: true,
    },
    // 8: crossbow
    WeaponDef {
        melee: None,
        ranged: Some(RangedWeaponSpec {
            mtype: BOLT, long: true, ammo: 30, range: 380.0, draw: 0.95, rest: 0.25, speed: 430.0, power: 2.6,
            drill: DrillSpec { ammo: 18, range: 290.0, draw: 1.3, rest: 1.9, vary: 1.3 },
        }),
        two_handed: true,
    },
];

pub const SIDEARM: MeleeSpec = MeleeSpec { dmg: 38.0, vary: 22.0, reach: 20.0, arc: 0.55, hits: 2, windup: 0.14, recover: 0.18, cost: 8.0, anti_horse: 0.0, pierce: 0.0, troop: 1.0 };
pub const SHORT_SWORD: MeleeSpec = MeleeSpec { dmg: 42.0, vary: 26.0, reach: 22.5, arc: 0.55, hits: 2, windup: 0.16, recover: 0.18, cost: 8.0, anti_horse: 0.0, pierce: 0.0, troop: 0.48 };
pub const DAGGER: MeleeSpec = MeleeSpec { dmg: 28.0, vary: 20.0, reach: 19.0, arc: 0.55, hits: 2, windup: 0.16, recover: 0.18, cost: 8.0, anti_horse: 0.0, pierce: 0.0, troop: 0.48 };

#[derive(Clone, Copy)]
pub struct ShieldDef {
    pub cos: f32,
    pub cost: f32,
    pub speed: f32,
    pub blades_only: bool,
}

pub const SHIELDS: [ShieldDef; NUM_SHIELDS] = [
    ShieldDef { cos: 0.75, cost: 18.0, speed: 1.05, blades_only: false }, // 0: none
    ShieldDef { cos: 0.5, cost: 12.0, speed: 1.03, blades_only: true },   // 1: buckler
    ShieldDef { cos: 0.4, cost: 11.0, speed: 1.0, blades_only: false },   // 2: round
    ShieldDef { cos: 0.22, cost: 9.0, speed: 0.96, blades_only: false },  // 3: kite
    ShieldDef { cos: 0.05, cost: 7.0, speed: 0.9, blades_only: false },   // 4: tower
];

#[derive(Clone, Copy)]
pub struct ArmourDef {
    pub taken: f32,
    pub speed: f32,
    pub regen: f32,
}

pub const ARMOURS: [ArmourDef; NUM_ARMOURS] = [
    ArmourDef { taken: 0.95, speed: 1.1, regen: 1.2 },  // 0: cloth
    ArmourDef { taken: 0.84, speed: 1.05, regen: 1.1 }, // 1: leather
    ArmourDef { taken: 0.72, speed: 1.0, regen: 1.0 },  // 2: mail
    ArmourDef { taken: 0.62, speed: 0.94, regen: 0.9 }, // 3: scale
    ArmourDef { taken: 0.5, speed: 0.87, regen: 0.8 },  // 4: plate
];

#[derive(Clone, Copy)]
pub struct HelmetDef {
    pub melee: f32,
    pub missile: f32,
    pub regen: f32,
}

pub const HELMETS: [HelmetDef; NUM_HELMETS] = [
    HelmetDef { melee: 1.0, missile: 1.0, regen: 1.1 },    // 0: bare
    HelmetDef { melee: 0.94, missile: 0.94, regen: 1.05 }, // 1: hood
    HelmetDef { melee: 0.9, missile: 0.85, regen: 1.0 },   // 2: nasal
    HelmetDef { melee: 0.97, missile: 0.6, regen: 1.0 },   // 3: kettle
    HelmetDef { melee: 0.86, missile: 0.75, regen: 0.95 }, // 4: sallet
    HelmetDef { melee: 0.78, missile: 0.85, regen: 0.9 },  // 5: great
];

#[derive(Clone, Copy)]
pub struct MountDef {
    pub speed: f32,
    pub hp: f32,
    pub impact: f32,
    pub mass: f32,
}

pub const MOUNTS: [MountDef; NUM_MOUNTS] = [
    MountDef { speed: 78.0, hp: 0.0, impact: 0.0, mass: 0.0 },    // 0: foot
    MountDef { speed: 165.0, hp: 100.0, impact: 1.3, mass: 5.0 }, // 1: courser
    MountDef { speed: 138.0, hp: 240.0, impact: 2.1, mass: 7.0 }, // 2: warhorse
    MountDef { speed: 118.0, hp: 400.0, impact: 2.0, mass: 8.0 }, // 3: barded
];

pub const DEFAULT_LOADOUT: [u8; 6] = [0, 2, 2, 0, 0, 0]; // sword, round, mail, bare, foot, gold

pub const UNIT_HP: [f32; ND] = [100.0, 100.0, 90.0, 70.0, 100.0];

// Unit experience tiers. Veteran is 1.5x better than Recruit across all stats.
pub const TIER_RECRUIT: u8 = 0;
pub const TIER_PROFESSIONAL: u8 = 1;
pub const TIER_VETERAN: u8 = 2;
pub const TIER_MULT: [f32; 3] = [1.0, 1.25, 1.5];

/// Per-character stats: Strength (damage), Agility (attack speed), Endurance (stamina), Vitality (health).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stats {
    pub strength: f32,
    pub agility: f32,
    pub endurance: f32,
    pub vitality: f32,
}

impl Stats {
    #[inline] pub fn dmg_mul(&self) -> f32 { self.strength / 10.0 }
    #[inline] pub fn atk_speed_mul(&self) -> f32 { self.agility / 10.0 }
    #[inline] pub fn stam_mul(&self) -> f32 { self.endurance / 10.0 }
    #[inline] pub fn hp_mul(&self) -> f32 { self.vitality / 10.0 }
}

/// Recruit-tier baseline stats per unit: [Men-at-arms, Spearmen, Skirmishers, Archers, Cavalry].
pub const UNIT_BASE_STATS: [Stats; ND] = [
    Stats { strength: 10.0, agility: 10.0, endurance: 10.0, vitality: 10.0 }, // Men-at-arms
    Stats { strength: 10.0, agility: 9.0,  endurance: 11.0, vitality: 10.0 }, // Spearmen
    Stats { strength: 9.0,  agility: 12.0, endurance: 11.0, vitality: 8.0 },  // Skirmishers
    Stats { strength: 8.0,  agility: 12.0, endurance: 9.0,  vitality: 8.0 },  // Archers
    Stats { strength: 12.0, agility: 10.0, endurance: 11.0, vitality: 11.0 }, // Cavalry
];

/// Baseline stats for the player hero (scaled to Veteran tier in `compute_stats`).
pub const HERO_BASE_STATS: Stats = Stats { strength: 10.0, agility: 10.0, endurance: 10.0, vitality: 10.0 };

/// Deterministic tier assignment for soldier number `n` of a unit (40% Recruit, 40% Professional, 20% Veteran).
pub fn pick_tier(unit: usize, n: u32) -> u8 {
    const POOL: [u8; 5] = [TIER_RECRUIT, TIER_RECRUIT, TIER_PROFESSIONAL, TIER_PROFESSIONAL, TIER_VETERAN];
    let mut h = n.wrapping_add(1).wrapping_mul(0x9E37_79B1)
        ^ ((unit as u32).wrapping_add(7)).wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = h ^ (h >> 13);
    POOL[(h as usize) % POOL.len()]
}

/// Compute scaled character stats for a unit (`None` for the player hero) and tier.
pub fn compute_stats(unit: Option<usize>, tier: u8) -> Stats {
    let base = match unit {
        Some(u) => UNIT_BASE_STATS[u.min(ND - 1)],
        None => HERO_BASE_STATS,
    };
    let mult = TIER_MULT[(tier as usize).min(2)];
    Stats {
        strength: base.strength * mult,
        agility: base.agility * mult,
        endurance: base.endurance * mult,
        vitality: base.vitality * mult,
    }
}

pub fn unit_pool(unit: usize, slot: usize) -> &'static [u8] {
    match (unit, slot) {
        // 0: Men-at-arms
        (0, 0) => &[0, 0, 0, 1, 4], // sword, sword, sword, mace, axe
        (0, 1) => &[2, 3, 2],       // round, kite, round
        (0, 2) => &[2, 1, 3, 2, 4], // mail, leather, scale, mail, plate
        (0, 3) => &[2, 3, 4, 5],    // nasal, kettle, sallet, great
        (0, 4) => &[0],             // foot
        // 1: Spearmen
        (1, 0) => &[2, 2, 2, 3], // spear, spear, spear, halberd
        (1, 1) => &[2, 4, 3],    // round, tower, kite
        (1, 2) => &[2, 1, 0, 3], // mail, leather, cloth, scale
        (1, 3) => &[3, 2, 1],    // kettle, nasal, hood
        (1, 4) => &[0],          // foot
        // 2: Skirmishers
        (2, 0) => &[5, 5, 6], // javelin, javelin, hatchet
        (2, 1) => &[1, 2],    // buckler, round
        (2, 2) => &[1, 0],    // leather, cloth
        (2, 3) => &[1, 0, 2], // hood, bare, nasal
        (2, 4) => &[0],       // foot
        // 3: Archers
        (3, 0) => &[7, 7, 7, 8], // bow, bow, bow, crossbow
        (3, 1) => &[0],          // none
        (3, 2) => &[0, 1],       // cloth, leather
        (3, 3) => &[1, 0, 3],    // hood, bare, kettle
        (3, 4) => &[0],          // foot
        // 4: Cavalry
        (4, 0) => &[0, 0, 2, 1], // sword, sword, spear, mace
        (4, 1) => &[3, 2],       // kite, round
        (4, 2) => &[2, 3, 4],    // mail, scale, plate
        (4, 3) => &[2, 5, 4],    // nasal, great, sallet
        (4, 4) => &[1, 2, 2, 3], // courser, warhorse, warhorse, barded
        _ => &[0],
    }
}

pub fn slot_max(slot: usize) -> usize {
    match slot {
        0 => NUM_WEAPONS,
        1 => NUM_SHIELDS,
        2 => NUM_ARMOURS,
        3 => NUM_HELMETS,
        4 => NUM_MOUNTS,
        5 => NUM_CRESTS,
        _ => 1,
    }
}

/// Equipment choice for one soldier of `unit`. `choice` entries of `< 0` mean mixed.
pub fn pick_kit(unit: usize, choice: &[i8; 5], n: u32) -> [u8; 6] {
    let mut pick = [0u8; 6];
    for k in 0..5 {
        let fixed = choice[k];
        if fixed >= 0 && (fixed as usize) < slot_max(k) {
            pick[k] = fixed as u8;
        } else {
            let pool = unit_pool(unit, k);
            let mut h = n.wrapping_add(1).wrapping_mul(0x9E37_79B1)
                ^ ((k as u32).wrapping_add(1)).wrapping_mul(0x85EB_CA6B);
            h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
            h = h ^ (h >> 13);
            pick[k] = pool[(h as usize) % pool.len()];
        }
    }
    pick[5] = 0; // gold crest default for troops
    pick
}

#[derive(Clone, Copy)]
pub struct RangedGear {
    pub mtype: u8,
    pub long: bool,
    pub ammo: u8,
    pub range: f32,
    pub draw: f32,
    pub rest: f32,
    pub vary: f32,
    pub speed: f32,
    pub power: f32,
}

#[derive(Clone, Copy)]
pub struct Gear {
    pub mounted: bool,
    pub melee: MeleeSpec,
    pub engage: f32,
    pub ranged: Option<RangedGear>,
    pub hp: f32,
    pub impact: f32,
    pub speed: f32,
    pub regen: f32,
    pub has_shield: bool,
    pub stops_missiles: bool,
    pub block_cos: f32,
    pub block_cost: f32,
    pub vs_melee: f32,
    pub vs_missile: f32,
    pub mass: f32,
    pub rad: f32,
    pub half: f32,
    pub code: u32,
    pub spent: u32,
}

pub fn build_gear(choice: &[u8; 6], unit: i32) -> Gear {
    let mut pick = *choice;
    for s in 0..6 {
        if (pick[s] as usize) >= slot_max(s) {
            pick[s] = DEFAULT_LOADOUT[s];
        }
    }
    let wdef = WEAPONS[pick[0] as usize];
    if wdef.two_handed {
        pick[1] = 0; // none
    }
    let shield = SHIELDS[pick[1] as usize];
    let armour = ARMOURS[pick[2] as usize];
    let helmet = HELMETS[pick[3] as usize];
    let mount = MOUNTS[pick[4] as usize];
    let mounted = pick[4] != 0;
    let troop = unit >= 0;

    let raw_melee = match (wdef.melee, wdef.ranged) {
        (Some(m), _) => m,
        (None, Some(r)) => {
            if !troop {
                SIDEARM
            } else if r.long {
                DAGGER
            } else {
                SHORT_SWORD
            }
        }
        (None, None) => SIDEARM,
    };

    let melee = if troop {
        let share = raw_melee.troop;
        MeleeSpec {
            dmg: raw_melee.dmg * share,
            vary: raw_melee.vary * share,
            reach: raw_melee.reach * 0.79 + if mounted { 5.0 } else { 0.0 },
            arc: raw_melee.arc - if mounted { 0.25 } else { 0.0 },
            hits: 1,
            windup: raw_melee.windup * 1.9,
            recover: raw_melee.recover * 1.9,
            cost: CFG_ATTACK_COST,
            anti_horse: raw_melee.anti_horse,
            pierce: raw_melee.pierce,
            troop: share,
        }
    } else {
        raw_melee
    };

    let ranged = wdef.ranged.map(|r| {
        if troop {
            RangedGear {
                mtype: r.mtype,
                long: r.long,
                ammo: r.drill.ammo,
                range: r.drill.range,
                draw: r.drill.draw,
                rest: r.drill.rest,
                vary: r.drill.vary,
                speed: r.speed,
                power: r.power,
            }
        } else {
            RangedGear {
                mtype: r.mtype,
                long: r.long,
                ammo: r.ammo,
                range: r.range,
                draw: r.draw,
                rest: r.rest,
                vary: 0.0,
                speed: r.speed,
                power: r.power,
            }
        }
    });

    let bits = 1024 * (pick[2] as u32)
        + 8192 * (pick[3] as u32)
        + 65536 * (pick[1] as u32)
        + 4194304 * (pick[4] as u32)
        + if troop { 0 } else { 32 + 524288 * (pick[5] as u32) };

    let hp = if troop {
        UNIT_HP[unit as usize] + mount.hp * 0.25
    } else {
        CFG_HERO_HP + mount.hp
    };
    let impact = mount.impact * if troop { 50.0 } else { 72.0 };
    let speed_mul = if mounted {
        1.0 + (armour.speed * shield.speed - 1.0) * 0.4
    } else {
        armour.speed * shield.speed
    };
    let speed = speed_mul * mount.speed * if !troop { 1.0 } else if mounted { 0.82 } else { 0.59 };
    let mass = if troop {
        if mount.mass > 0.0 { mount.mass } else { 1.0 }
    } else if mounted {
        16.0
    } else {
        5.7
    };
    let rad = if troop {
        if mounted { 4.6 } else { CFG_RADIUS }
    } else if mounted {
        5.7
    } else {
        CFG_HERO_RADIUS
    };
    let half = if !mounted {
        0.0
    } else if troop {
        6.5
    } else {
        8.0
    };

    let code = bits + 64 * (pick[0] as u32);
    let spent = bits + if wdef.ranged.map(|r| !r.long).unwrap_or(false) { 0 } else { 64 * (pick[0] as u32) };

    Gear {
        mounted,
        melee,
        engage: melee.reach * 0.915,
        ranged,
        hp,
        impact,
        speed,
        regen: armour.regen * helmet.regen,
        has_shield: pick[1] != 0,
        stops_missiles: pick[1] != 0 && !shield.blades_only,
        block_cos: shield.cos,
        block_cost: shield.cost * if troop { CFG_BLOCK_COST / 11.0 } else { 1.0 },
        vs_melee: armour.taken * helmet.melee,
        vs_missile: armour.taken * helmet.missile,
        mass,
        rad,
        half,
        code,
        spent,
    }
}
