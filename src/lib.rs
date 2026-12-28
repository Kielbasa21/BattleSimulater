//! C-ABI / WebAssembly interface for BattleSimulater.
//! Zero external crate dependencies: compiles directly to `wasm32-unknown-unknown` and
//! exposes flat typed-array pointers into linear memory for zero-copy rendering in JS.

pub mod data;
pub mod sim;

use data::{build_gear, DEFAULT_LOADOUT, ND};
use sim::{InputState, Sim, SimOpts};
use std::slice;

#[no_mangle]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[no_mangle]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() && len > 0 {
        drop(Vec::from_raw_parts(ptr, 0, len));
    }
}

/// Create a new simulation instance.
/// `loadout_ptr`: optional pointer to 6 `u8` slot indices (`[weapon, shield, armour, helmet, mount, crest]`).
/// `kits_ptr`: optional pointer to `2 * 5 * 5 = 50` `i8` slot indices (`-1` = mixed).
#[no_mangle]
pub unsafe extern "C" fn sim_new(
    n_blue: usize,
    n_red: usize,
    seed: u32,
    gap: f32,
    archers: f32,
    cavalry: f32,
    hero: u32,
    auto_blue: u32,
    loadout_ptr: *const u8,
    kits_ptr: *const i8,
) -> *mut Sim {
    let mut loadout = DEFAULT_LOADOUT;
    if !loadout_ptr.is_null() {
        let s = slice::from_raw_parts(loadout_ptr, 6);
        loadout.copy_from_slice(s);
    }
    let mut kits = [[[-1i8; 5]; ND]; 2];
    if !kits_ptr.is_null() {
        let s = slice::from_raw_parts(kits_ptr, 2 * ND * 5);
        for t in 0..2 {
            for u in 0..ND {
                for slot in 0..5 {
                    kits[t][u][slot] = s[(t * ND + u) * 5 + slot];
                }
            }
        }
    }
    let sim = Box::new(Sim::new(
        n_blue,
        n_red,
        SimOpts {
            seed,
            gap,
            archers,
            cavalry,
            hero: hero != 0,
            auto_blue: auto_blue != 0,
            loadout,
            kits,
            plans: None,
            cav_plans: None,
        },
    ));
    Box::into_raw(sim)
}

#[no_mangle]
pub unsafe extern "C" fn sim_free(ptr: *mut Sim) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

#[no_mangle]
pub unsafe extern "C" fn sim_step(ptr: *mut Sim, dt: f32) {
    (*ptr).step(dt);
}

#[no_mangle]
pub unsafe extern "C" fn sim_command(ptr: *mut Sim, team: usize, mask: u32, order: u8, mx: f32, my: f32) {
    (*ptr).command(team, mask, order, mx, my);
}

#[no_mangle]
pub unsafe extern "C" fn sim_set_input(
    ptr: *mut Sim,
    mx: f32,
    my: f32,
    aim: f32,
    tx: f32,
    ty: f32,
    attack: u32,
    block: u32,
) {
    (*ptr).input = InputState {
        mx,
        my,
        aim,
        tx,
        ty,
        attack: attack != 0,
        block: block != 0,
    };
}

#[no_mangle]
pub unsafe extern "C" fn sim_set_loadout(ptr: *mut Sim, loadout_ptr: *const u8) {
    if loadout_ptr.is_null() { return; }
    let s = slice::from_raw_parts(loadout_ptr, 6);
    let mut l = [0u8; 6];
    l.copy_from_slice(s);
    (*ptr).loadout = l;
    (*ptr).gear = build_gear(&l, -1);
}

// Scalar getters
#[no_mangle] pub unsafe extern "C" fn sim_n(ptr: *const Sim) -> usize { (*ptr).n_total }
#[no_mangle] pub unsafe extern "C" fn sim_n_live(ptr: *const Sim) -> usize { (*ptr).n_live }
#[no_mangle] pub unsafe extern "C" fn sim_width(ptr: *const Sim) -> f32 { (*ptr).width }
#[no_mangle] pub unsafe extern "C" fn sim_height(ptr: *const Sim) -> f32 { (*ptr).height }
#[no_mangle] pub unsafe extern "C" fn sim_time(ptr: *const Sim) -> f32 { (*ptr).time }
#[no_mangle] pub unsafe extern "C" fn sim_count_blue(ptr: *const Sim) -> i32 { (*ptr).count[0] }
#[no_mangle] pub unsafe extern "C" fn sim_count_red(ptr: *const Sim) -> i32 { (*ptr).count[1] }
#[no_mangle] pub unsafe extern "C" fn sim_hero(ptr: *const Sim) -> i32 { (*ptr).hero }
#[no_mangle] pub unsafe extern "C" fn sim_hero_x(ptr: *const Sim) -> f32 { (*ptr).hero_x }
#[no_mangle] pub unsafe extern "C" fn sim_hero_y(ptr: *const Sim) -> f32 { (*ptr).hero_y }
#[no_mangle] pub unsafe extern "C" fn sim_hero_ride(ptr: *const Sim) -> f32 { (*ptr).hero_ride }
#[no_mangle] pub unsafe extern "C" fn sim_hero_kills(ptr: *const Sim) -> i32 { (*ptr).hero_kills }
#[no_mangle] pub unsafe extern "C" fn sim_promotions(ptr: *const Sim) -> i32 { (*ptr).promotions }
#[no_mangle] pub unsafe extern "C" fn sim_m_n(ptr: *const Sim) -> usize { (*ptr).m_n }
#[no_mangle] pub unsafe extern "C" fn sim_m_cap(ptr: *const Sim) -> usize { (*ptr).m_cap }
#[no_mangle] pub unsafe extern "C" fn sim_ev_n(ptr: *const Sim) -> usize { (*ptr).ev_n }
#[no_mangle] pub unsafe extern "C" fn sim_ev_clear(ptr: *mut Sim) { (*ptr).ev_n = 0; }
#[no_mangle] pub unsafe extern "C" fn sim_dead_n(ptr: *const Sim) -> usize { (*ptr).dead.len() }
#[no_mangle] pub unsafe extern "C" fn sim_dead_ptr(ptr: *const Sim) -> *const i32 { (*ptr).dead.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_dead_clear(ptr: *mut Sim) { (*ptr).dead.clear(); }

// Landing helper (writes x, y to out_ptr)
#[no_mangle]
pub unsafe extern "C" fn sim_landing(ptr: *const Sim, tx: f32, ty: f32, out_ptr: *mut f32) {
    let (lx, ly) = (*ptr).landing(tx, ty);
    *out_ptr = lx;
    *out_ptr.add(1) = ly;
}

// Array pointer getters for zero-copy typed-array views
#[no_mangle] pub unsafe extern "C" fn sim_x_ptr(ptr: *const Sim) -> *const f32 { (*ptr).x.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_y_ptr(ptr: *const Sim) -> *const f32 { (*ptr).y.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_px_ptr(ptr: *const Sim) -> *const f32 { (*ptr).px.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_py_ptr(ptr: *const Sim) -> *const f32 { (*ptr).py.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_ang_ptr(ptr: *const Sim) -> *const f32 { (*ptr).ang.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_hp_ptr(ptr: *const Sim) -> *const f32 { (*ptr).hp.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_max_hp_ptr(ptr: *const Sim) -> *const f32 { (*ptr).max_hp.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_stam_ptr(ptr: *const Sim) -> *const f32 { (*ptr).stam.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_max_stam_ptr(ptr: *const Sim) -> *const f32 { (*ptr).max_stam.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_tier_ptr(ptr: *const Sim) -> *const u8 { (*ptr).tier.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_str_ptr(ptr: *const Sim) -> *const f32 { (*ptr).str_stat.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_agi_ptr(ptr: *const Sim) -> *const f32 { (*ptr).agi_stat.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_end_ptr(ptr: *const Sim) -> *const f32 { (*ptr).end_stat.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_vit_ptr(ptr: *const Sim) -> *const f32 { (*ptr).vit_stat.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_timer_ptr(ptr: *const Sim) -> *const f32 { (*ptr).timer.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_dur_ptr(ptr: *const Sim) -> *const f32 { (*ptr).dur.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_flash_ptr(ptr: *const Sim) -> *const f32 { (*ptr).flash.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_team_ptr(ptr: *const Sim) -> *const u8 { (*ptr).team.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_kind_ptr(ptr: *const Sim) -> *const u8 { (*ptr).kind.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_state_ptr(ptr: *const Sim) -> *const u8 { (*ptr).state.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_ammo_ptr(ptr: *const Sim) -> *const u8 { (*ptr).ammo.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_mounted_ptr(ptr: *const Sim) -> *const u8 { (*ptr).mounted.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_kit_code_ptr(ptr: *const Sim) -> *const u32 { (*ptr).kit_code.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_kit_spent_ptr(ptr: *const Sim) -> *const u32 { (*ptr).kit_spent.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_live_ptr(ptr: *const Sim) -> *const i32 { (*ptr).live.as_ptr() }

// Division summaries (10 entries: 0..5 blue, 5..10 red)
#[no_mangle] pub unsafe extern "C" fn sim_div_order_ptr(ptr: *const Sim) -> *const u8 { (*ptr).div_order.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_div_cx_ptr(ptr: *const Sim) -> *const f32 { (*ptr).div_cx.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_div_cy_ptr(ptr: *const Sim) -> *const f32 { (*ptr).div_cy.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_div_n_ptr(ptr: *const Sim) -> *const i32 { (*ptr).div_n.as_ptr() }

// Missiles
#[no_mangle] pub unsafe extern "C" fn sim_m_x_ptr(ptr: *const Sim) -> *const f32 { (*ptr).m_x.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_m_y_ptr(ptr: *const Sim) -> *const f32 { (*ptr).m_y.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_m_vx_ptr(ptr: *const Sim) -> *const f32 { (*ptr).m_vx.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_m_vy_ptr(ptr: *const Sim) -> *const f32 { (*ptr).m_vy.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_m_life_ptr(ptr: *const Sim) -> *const f32 { (*ptr).m_life.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_m_dur_ptr(ptr: *const Sim) -> *const f32 { (*ptr).m_dur.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_m_type_ptr(ptr: *const Sim) -> *const u8 { (*ptr).m_type.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_m_team_ptr(ptr: *const Sim) -> *const u8 { (*ptr).m_team.as_ptr() }

// Events
#[no_mangle] pub unsafe extern "C" fn sim_ev_type_ptr(ptr: *const Sim) -> *const u8 { (*ptr).ev_type.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_ev_x_ptr(ptr: *const Sim) -> *const f32 { (*ptr).ev_x.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_ev_y_ptr(ptr: *const Sim) -> *const f32 { (*ptr).ev_y.as_ptr() }
#[no_mangle] pub unsafe extern "C" fn sim_ev_t_ptr(ptr: *const Sim) -> *const u8 { (*ptr).ev_t.as_ptr() }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::CHARGE;

    #[test]
    fn battle_runs_and_deals_damage() {
        let mut s = Sim::new(
            150,
            150,
            SimOpts { seed: 7, gap: 60.0, hero: false, auto_blue: true, ..SimOpts::default() },
        );
        for _ in 0..400 {
            s.step(1.0 / 60.0);
        }
        assert!(s.count[0] + s.count[1] < 300, "expected casualties after 400 ticks");
        assert_eq!(s.count[0] + s.count[1], s.n_live as i32);
    }

    #[test]
    fn deterministic_for_same_seed() {
        let run = || {
            let mut s = Sim::new(
                100,
                100,
                SimOpts { seed: 42, gap: 80.0, hero: true, auto_blue: true, ..SimOpts::default() },
            );
            s.command(0, 31, CHARGE, 0.0, 0.0);
            for _ in 0..200 {
                s.step(1.0 / 60.0);
            }
            (s.count, s.hero_kills, s.n_live, s.x[0], s.y[0])
        };
        let a = run();
        let b = run();
        assert_eq!(a.0, b.0);
        assert_eq!(a.1, b.1);
        assert_eq!(a.2, b.2);
        assert_eq!(a.3.to_bits(), b.3.to_bits());
        assert_eq!(a.4.to_bits(), b.4.to_bits());
    }

    #[test]
    fn veteran_stats_are_1_5x_recruit() {
        use crate::data::{compute_stats, TIER_PROFESSIONAL, TIER_RECRUIT, TIER_VETERAN};
        for u in 0..ND {
            let r = compute_stats(Some(u), TIER_RECRUIT);
            let p = compute_stats(Some(u), TIER_PROFESSIONAL);
            let v = compute_stats(Some(u), TIER_VETERAN);
            assert!((p.strength / r.strength - 1.25).abs() < 1e-6);
            assert!((v.strength / r.strength - 1.5).abs() < 1e-6);
            assert!((v.agility / r.agility - 1.5).abs() < 1e-6);
            assert!((v.endurance / r.endurance - 1.5).abs() < 1e-6);
            assert!((v.vitality / r.vitality - 1.5).abs() < 1e-6);
            assert!((v.dmg_mul() / r.dmg_mul() - 1.5).abs() < 1e-6);
            assert!((v.atk_speed_mul() / r.atk_speed_mul() - 1.5).abs() < 1e-6);
            assert!((v.stam_mul() / r.stam_mul() - 1.5).abs() < 1e-6);
            assert!((v.hp_mul() / r.hp_mul() - 1.5).abs() < 1e-6);
        }
    }

    #[test]
    fn sim_assigns_all_three_tiers_and_scales_pools() {
        let s = Sim::new(200, 200, SimOpts { seed: 7, hero: true, ..SimOpts::default() });
        let mut seen = [0usize; 3];
        for i in 0..s.n_total {
            seen[s.tier[i] as usize] += 1;
            let st = crate::data::compute_stats(
                if i as i32 == s.hero { None } else { Some(s.kind[i] as usize) },
                s.tier[i],
            );
            assert!((s.str_stat[i] - st.strength).abs() < 1e-6);
            assert!((s.agi_stat[i] - st.agility).abs() < 1e-6);
            assert!((s.end_stat[i] - st.endurance).abs() < 1e-6);
            assert!((s.vit_stat[i] - st.vitality).abs() < 1e-6);
            assert!((s.max_stam[i] - crate::data::CFG_STAMINA * st.stam_mul()).abs() < 1e-4);
        }
        assert!(seen[0] > 0 && seen[1] > 0 && seen[2] > 0, "expected all 3 tiers spawned: {:?}", seen);
        let h = s.hero as usize;
        assert_eq!(s.tier[h], crate::data::TIER_VETERAN);
    }
}
