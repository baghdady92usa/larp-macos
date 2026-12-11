//! Crowd and traffic density, scaled where the title reads them.
//!
//! The title's population code asks five small functions for a multiplier,
//! each returned as a float in `xmm0`: the part of the pedestrian pool it
//! wants filled, the ambient and the scenario pedestrian densities, and the
//! densities of driven and of parked vehicles. The hooks (`apps/larp`
//! `hooks.rs` `population`; their table: `larp_game::hooks::Population`)
//! multiply what each returns by a scale kept here, so the title spawns
//! fewer people and cars, or more, with no asset changed.
//!
//! Two scales, each 0.0 to 1.5 and 1.0 when not asked for: the crowd's
//! ([`set_crowd`]) and the traffic's ([`set_traffic`]). The crowd's also
//! scales the wanted part of the pedestrian pool, but never above 1.0, so
//! the pool is not asked for more than it holds. A group whose hooks are
//! not all placed stays at 1.0 ([`mark_hooked`]), so none is scaled in
//! part.
//!
//! Asked for by `LARP_CROWD_DENSITY` and `LARP_TRAFFIC_DENSITY`
//! ([`env_scale`]), read once at start, and by the settings menu's two rows
//! (`crate::settings`, `crowd_density` and `traffic_density`): what a row
//! keeps is given to its variable at the start where the environment leaves
//! it, and a change of the row sets the scale while the title runs. The
//! rows ask [`crowd_hooked`] and [`traffic_hooked`] whether they have an
//! effect at all: the getters are known for one build of the title.
//!
//! From vodka (github.com/skuza-oss/vodka, GPL-3.0-or-later, 225e47f and
//! bd7ba0d), without its settings rows and its launcher's.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// The largest scale taken, as in vodka.
const MAX_DENSITY_SCALE: f32 = 1.5;

/// The floats (as bits) the hooks multiply by, which live beside the hooks
/// so each reaches its own with one RIP-relative operand.
struct HookTargets {
    crowd_cap: &'static AtomicU32,
    crowd: &'static AtomicU32,
    traffic: &'static AtomicU32,
}

struct PopulationState {
    crowd_scale_bits: AtomicU32,
    crowd_cap_scale_bits: AtomicU32,
    traffic_scale_bits: AtomicU32,
    crowd_hooked: AtomicBool,
    traffic_hooked: AtomicBool,
    targets: OnceLock<HookTargets>,
}

static STATE: PopulationState = PopulationState::new();

fn clamp_scale(scale: Option<f32>) -> f32 {
    match scale {
        Some(v) if v.is_finite() => v.clamp(0.0, MAX_DENSITY_SCALE),
        _ => 1.0,
    }
}

impl PopulationState {
    const fn new() -> Self {
        Self {
            crowd_scale_bits: AtomicU32::new(1.0_f32.to_bits()),
            crowd_cap_scale_bits: AtomicU32::new(1.0_f32.to_bits()),
            traffic_scale_bits: AtomicU32::new(1.0_f32.to_bits()),
            crowd_hooked: AtomicBool::new(false),
            traffic_hooked: AtomicBool::new(false),
            targets: OnceLock::new(),
        }
    }

    fn set_hook_targets(
        &self,
        crowd_cap: &'static AtomicU32,
        crowd: &'static AtomicU32,
        traffic: &'static AtomicU32,
    ) {
        let _ = self.targets.set(HookTargets {
            crowd_cap,
            crowd,
            traffic,
        });
        self.sync_targets();
    }

    fn mark_hooked(&self, crowd: bool, traffic: bool) {
        self.crowd_hooked.store(crowd, Ordering::Release);
        self.traffic_hooked.store(traffic, Ordering::Release);
        self.sync_targets();
    }

    /// What the hooks multiply by, brought up to date: the scales asked
    /// for, or 1.0 for a group that is not hooked.
    fn sync_targets(&self) {
        if let Some(t) = self.targets.get() {
            t.crowd_cap.store(self.effective_crowd_cap().to_bits(), Ordering::Release);
            t.crowd.store(self.effective_crowd().to_bits(), Ordering::Release);
            t.traffic.store(self.effective_traffic().to_bits(), Ordering::Release);
        }
    }

    fn set_crowd(&self, scale: Option<f32>) {
        let s = clamp_scale(scale);
        let cap = s.min(1.0).to_bits();
        let dens = s.to_bits();
        self.crowd_cap_scale_bits.store(cap, Ordering::Release);
        self.crowd_scale_bits.store(dens, Ordering::Release);
        self.sync_targets();
    }

    fn crowd(&self) -> f32 {
        f32::from_bits(self.crowd_scale_bits.load(Ordering::Acquire))
    }

    fn crowd_cap(&self) -> f32 {
        f32::from_bits(self.crowd_cap_scale_bits.load(Ordering::Acquire))
    }

    fn is_crowd_hooked(&self) -> bool {
        self.crowd_hooked.load(Ordering::Acquire)
    }

    fn effective_crowd(&self) -> f32 {
        if self.is_crowd_hooked() {
            self.crowd()
        } else {
            1.0
        }
    }

    fn effective_crowd_cap(&self) -> f32 {
        if self.is_crowd_hooked() {
            self.crowd_cap()
        } else {
            1.0
        }
    }

    fn set_traffic(&self, scale: Option<f32>) {
        let dens = clamp_scale(scale).to_bits();
        self.traffic_scale_bits.store(dens, Ordering::Release);
        self.sync_targets();
    }

    fn traffic(&self) -> f32 {
        f32::from_bits(self.traffic_scale_bits.load(Ordering::Acquire))
    }

    fn is_traffic_hooked(&self) -> bool {
        self.traffic_hooked.load(Ordering::Acquire)
    }

    fn effective_traffic(&self) -> f32 {
        if self.is_traffic_hooked() {
            self.traffic()
        } else {
            1.0
        }
    }
}

/// Names the three floats (as bits) the hooks multiply by: the wanted part
/// of the pedestrian pool, the pedestrian densities and the vehicle
/// densities. They are statics of the hooks' own crate, so each hook loads
/// its scale with one RIP-relative `vmulss`; from here on every change of a
/// scale is written to them.
pub fn set_hook_targets(
    crowd_cap: &'static AtomicU32,
    crowd: &'static AtomicU32,
    traffic: &'static AtomicU32,
) {
    STATE.set_hook_targets(crowd_cap, crowd, traffic);
}

/// Says whether every hook of the crowd group (the wanted part of the
/// pool, the ambient and the scenario density) and of the traffic group
/// (driven and parked vehicles) was placed. A group that is not whole stays
/// at 1.0 whatever is asked of it.
pub fn mark_hooked(crowd: bool, traffic: bool) {
    STATE.mark_hooked(crowd, traffic);
}

/// Whether every getter of the crowd's group is hooked: only then does the
/// crowd's scale change anything. False on a build of the title the getters
/// are not known for, and where one of them was not as expected.
pub fn crowd_hooked() -> bool {
    STATE.is_crowd_hooked()
}

/// Whether both getters of the traffic's group are hooked ([`crowd_hooked`]).
pub fn traffic_hooked() -> bool {
    STATE.is_traffic_hooked()
}

/// Sets the crowd's scale: 0.0 to 1.5 (clamped), and 1.0 for `None` or a
/// value that is not a number. The wanted part of the pedestrian pool takes
/// the same scale but never more than 1.0.
pub fn set_crowd(scale: Option<f32>) {
    STATE.set_crowd(scale);
}

/// The crowd's scale as it was asked for.
pub fn crowd() -> f32 {
    STATE.crowd()
}

/// The scale of the wanted part of the pedestrian pool as it was asked
/// for: the crowd's, 1.0 at most.
pub fn crowd_cap() -> f32 {
    STATE.crowd_cap()
}

/// Sets the traffic's scale: 0.0 to 1.5 (clamped), and 1.0 for `None` or a
/// value that is not a number.
pub fn set_traffic(scale: Option<f32>) {
    STATE.set_traffic(scale);
}

/// The traffic's scale as it was asked for.
pub fn traffic() -> f32 {
    STATE.traffic()
}

/// A scale as a variable gives it: a percentage (`50%`) or a factor
/// (`0.5`), 0% to 150%. `None` for anything else, a value out of that range
/// included: it is refused, not clamped, so a typing mistake does not
/// become a run at another density than the one meant.
pub fn parse_scale(text: &str) -> Option<f32> {
    let t = text.trim();
    let v = if let Some(pct) = t.strip_suffix('%') {
        pct.trim().parse::<f64>().ok()? / 100.0
    } else {
        t.parse::<f64>().ok()?
    };
    (v.is_finite() && (0.0..=f64::from(MAX_DENSITY_SCALE)).contains(&v)).then_some(v as f32)
}

/// The scale the environment variable `name` asks for ([`parse_scale`]):
/// `None` when it is unset or blank, and `None` with a warning for a value
/// that is not a scale.
pub fn env_scale(name: &str) -> Option<f32> {
    let text = std::env::var(name).ok()?;
    if text.trim().is_empty() {
        return None;
    }
    let scale = parse_scale(&text);
    if scale.is_none() {
        tracing::warn!("{name}={text} is not a density (0% to 150%, or 0.0 to 1.5), not used");
    }
    scale
}

/// Held by every test that sets the process's scales, here and through the
/// menu's rows (`crate::settings`): the test harness runs tests on parallel
/// threads, and one would read what another set.
#[cfg(test)]
pub(crate) fn test_scales() -> std::sync::MutexGuard<'static, ()> {
    static HELD: std::sync::Mutex<()> = std::sync::Mutex::new(());
    HELD.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crowd_and_traffic_scales_clamp_safely() {
        let _scales = test_scales();
        set_crowd(None);
        assert_eq!(crowd(), 1.0);
        assert_eq!(crowd_cap(), 1.0);
        set_crowd(Some(-0.5));
        assert_eq!(crowd(), 0.0);
        assert_eq!(crowd_cap(), 0.0);
        set_crowd(Some(2.5));
        assert_eq!(crowd(), 1.5);
        assert_eq!(crowd_cap(), 1.0);
        set_crowd(Some(f32::NAN));
        assert_eq!(crowd(), 1.0);

        set_traffic(None);
        assert_eq!(traffic(), 1.0);
        set_traffic(Some(-1.0));
        assert_eq!(traffic(), 0.0);
        set_traffic(Some(3.0));
        assert_eq!(traffic(), 1.5);
        set_traffic(Some(f32::INFINITY));
        assert_eq!(traffic(), 1.0);

        set_crowd(None);
        set_traffic(None);
    }

    #[test]
    fn partial_hook_readiness_locks_failed_group_scales() {
        static TEST_CROWD_CAP: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
        static TEST_CROWD: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
        static TEST_TRAFFIC: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

        let state = PopulationState::new();
        let bits = |a: &AtomicU32| f32::from_bits(a.load(Ordering::Acquire));

        state.set_crowd(Some(0.4));
        state.set_traffic(Some(0.6));
        state.set_hook_targets(&TEST_CROWD_CAP, &TEST_CROWD, &TEST_TRAFFIC);
        assert_eq!(bits(&TEST_CROWD_CAP), 1.0);
        assert_eq!(bits(&TEST_CROWD), 1.0);
        assert_eq!(bits(&TEST_TRAFFIC), 1.0);

        state.mark_hooked(false, true);
        assert_eq!(bits(&TEST_CROWD_CAP), 1.0);
        assert_eq!(bits(&TEST_CROWD), 1.0);
        assert!((bits(&TEST_TRAFFIC) - 0.6).abs() < 1e-6);

        state.mark_hooked(true, true);
        assert!((bits(&TEST_CROWD_CAP) - 0.4).abs() < 1e-6);
        assert!((bits(&TEST_CROWD) - 0.4).abs() < 1e-6);
        assert!((bits(&TEST_TRAFFIC) - 0.6).abs() < 1e-6);
    }

    /// A group says it is hooked only once all its hooks are placed, each
    /// group for itself: what the menu's rows go by.
    #[test]
    fn a_group_is_hooked_only_when_it_is_marked_so() {
        let state = PopulationState::new();
        assert!(!state.is_crowd_hooked() && !state.is_traffic_hooked());
        state.mark_hooked(false, true);
        assert!(!state.is_crowd_hooked() && state.is_traffic_hooked());
        state.mark_hooked(true, false);
        assert!(state.is_crowd_hooked() && !state.is_traffic_hooked());
    }

    /// A crowd above 1.0 raises the densities but not the wanted part of
    /// the pool, which the title's pool could not fill.
    #[test]
    fn a_crowd_above_one_leaves_the_pool_part_at_one() {
        static TEST_CROWD_CAP: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
        static TEST_CROWD: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
        static TEST_TRAFFIC: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

        let state = PopulationState::new();
        let bits = |a: &AtomicU32| f32::from_bits(a.load(Ordering::Acquire));

        state.set_hook_targets(&TEST_CROWD_CAP, &TEST_CROWD, &TEST_TRAFFIC);
        state.mark_hooked(true, true);
        state.set_crowd(Some(1.5));
        assert_eq!(bits(&TEST_CROWD_CAP), 1.0);
        assert_eq!(bits(&TEST_CROWD), 1.5);
        assert_eq!(bits(&TEST_TRAFFIC), 1.0);
    }

    #[test]
    fn a_scale_is_a_percentage_or_a_factor_in_range() {
        assert_eq!(parse_scale("50%"), Some(0.5));
        assert_eq!(parse_scale("0.5"), Some(0.5));
        assert_eq!(parse_scale(" 25 % "), Some(0.25));
        assert_eq!(parse_scale("0"), Some(0.0));
        assert_eq!(parse_scale("0%"), Some(0.0));
        assert_eq!(parse_scale("1"), Some(1.0));
        assert_eq!(parse_scale("100%"), Some(1.0));
        assert_eq!(parse_scale("150%"), Some(1.5));
        assert_eq!(parse_scale("1.5"), Some(1.5));

        // Out of range is refused, not clamped.
        assert_eq!(parse_scale("151%"), None);
        assert_eq!(parse_scale("1.6"), None);
        assert_eq!(parse_scale("-10%"), None);
        assert_eq!(parse_scale("-0.1"), None);
        // `50` is a factor of fifty, not fifty percent.
        assert_eq!(parse_scale("50"), None);
        assert_eq!(parse_scale(""), None);
        assert_eq!(parse_scale("%"), None);
        assert_eq!(parse_scale("half"), None);
        assert_eq!(parse_scale("nan"), None);
        assert_eq!(parse_scale("inf"), None);
    }
}
