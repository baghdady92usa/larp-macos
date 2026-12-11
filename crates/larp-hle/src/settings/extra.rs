//! The new look's rows for what the layer reads at its start from
//! elsewhere than the settings file: the start options kept in the menu's
//! own file (read by `larp run` before the title starts, the environment
//! and the command line going first), the mouse and camera lines of
//! `controls.ini` (read by `crate::modules::gameinput`), and NVIDIA's
//! shader heap (read at the start, set by `larp nv-profile` as
//! Administrator). Two of the start options are the world's: the crowd's
//! and the traffic's density, which also change at once where the title's
//! getters of them are hooked (`crate::population`).

use std::sync::Mutex;

use crate::modules::gameinput::mouse;

use super::State;
use super::menu;

/// Where a row gets and sets its value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Store {
    /// The menu's own file, by its key.
    Menu,
    /// Live controls, shared with key rebinds and mouse hotkeys.
    Sensitivity,
    InvertY,
    WheelInvert,
    VehicleAutoCenter,
}

/// A row backed by the menu file or the live controls store.
pub(super) struct Start {
    pub(super) key: &'static str,
    pub(super) store: Store,
    /// Its values as kept and the message key of each one's name (or the
    /// name itself when it has no key); the first is the default.
    pub(super) values: &'static [(&'static str, &'static str)],
    /// The variable or option of the command line that goes first.
    pub(super) first: Option<&'static str>,
}

const OFF_ON: &[(&str, &str)] = &[("0", "menu.choice.off"), ("1", "menu.choice.on")];
const ON_OFF: &[(&str, &str)] = &[("1", "menu.choice.on"), ("0", "menu.choice.off")];
/// A family of the title's rays on a Mac (`larp_gpu::shader_replace::TRACE_FAMILIES`):
/// as `LARP_RT_MISS` has it, traced, or every ray a miss.
const RAYS: &[(&str, &str)] = &[("auto", "menu.choice.auto"), ("traced", "look.mac.rays.traced"), ("miss", "look.mac.rays.miss")];

/// A density of the world as a percentage of the title's own (`crate::population`): the
/// number is what the menu's file keeps, and its name, shown as it is, is also what the
/// row's variable is given at the start ([`density_asked`]). The title's own comes first.
const DENSITIES: &[(&str, &str)] = &[("100", "100%"), ("75", "75%"), ("50", "50%"), ("25", "25%"), ("0", "0%")];

/// Every start option, by its key in `LAYOUT` (`+key`).
pub(super) const STARTS: &[Start] = &[
    Start {
        key: "vehicle_auto_center",
        store: Store::VehicleAutoCenter,
        values: &[("1", "menu.choice.on"), ("auto", "menu.choice.auto"), ("0", "menu.choice.off")],
        first: None,
    },
    Start {
        key: "sensitivity",
        store: Store::Sensitivity,
        values: &[("1", "1"), ("0.25", "0.25"), ("0.5", "0.5"), ("0.75", "0.75"), ("1.25", "1.25"), ("1.5", "1.5"), ("2", "2"), ("3", "3")],
        first: None,
    },
    Start { key: "invert_y", store: Store::InvertY, values: OFF_ON, first: None },
    Start { key: "wheel_invert", store: Store::WheelInvert, values: OFF_ON, first: None },
    Start {
        key: "controls",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("mnk", "look.controls.mnk"), ("pad", "look.controls.pad")],
        first: Some("LARP_CONTROLS"),
    },
    Start {
        key: "prompts",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("xbox", "Xbox"), ("playstation", "PlayStation"), ("nintendo", "Nintendo"), ("keys", "look.prompts.keys")],
        first: Some("LARP_PROMPTS"),
    },
    Start {
        key: "ds_triggers",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("1", "menu.choice.on"), ("0", "menu.choice.off")],
        first: Some("LARP_DS_TRIGGERS"),
    },
    Start {
        key: "ds_trigger_strength",
        store: Store::Menu,
        values: &[
            ("strong", "look.intensity.strong"),
            ("medium", "look.intensity.medium"),
            ("weak", "look.intensity.weak"),
            ("off", "menu.choice.off"),
        ],
        first: Some("LARP_DS_TRIGGER_STRENGTH"),
    },
    Start {
        key: "ds_lightbar",
        store: Store::Menu,
        values: &[
            ("dynamic", "look.lightbar.dynamic"),
            ("off", "menu.choice.off"),
            ("blue", "look.lightbar.blue"),
            ("red", "look.lightbar.red"),
            ("amber", "look.lightbar.amber"),
            ("magenta", "look.lightbar.magenta"),
            ("white", "look.lightbar.white"),
        ],
        first: Some("LARP_DS_LIGHTBAR"),
    },
    Start {
        key: "ds_haptics",
        store: Store::Menu,
        values: &[("auto", "menu.choice.auto"), ("1", "menu.choice.on"), ("0", "menu.choice.off")],
        first: Some("LARP_DS_HAPTICS"),
    },
    Start {
        key: "haptics_gain",
        store: Store::Menu,
        values: &[
            ("8", "+8 dB"),
            ("0", "0 dB"),
            ("4", "+4 dB"),
            ("6", "+6 dB"),
            ("10", "+10 dB"),
            ("12", "+12 dB"),
            ("14", "+14 dB"),
        ],
        first: Some("LARP_HAPTICS_GAIN_DB"),
    },
    Start { key: "mfg_unlocker", store: Store::Menu, values: OFF_ON, first: Some("LARP_MFG_UNLOCKER") },
    Start {
        key: "fg_backend",
        store: Store::Menu,
        values: &[("ngx", "look.fg_backend.larp"), ("streamline", "Streamline")],
        first: Some("LARP_FG_BACKEND"),
    },
    Start {
        key: "perf_overlay",
        store: Store::Menu,
        values: &[("0", "menu.choice.off"), ("mini", "look.perf.small"), ("1", "look.perf.medium")],
        first: Some("LARP_PERF_OVERLAY"),
    },
    Start { key: "advisor", store: Store::Menu, values: ON_OFF, first: Some("LARP_NO_ADVISOR") },
    Start {
        key: "panel_shown",
        store: Store::Menu,
        values: &[("0", "menu.choice.off"), ("mini", "look.perf.small"), ("1", "look.perf.medium")],
        first: None,
    },
    Start {
        key: "panel_scale",
        store: Store::Menu,
        values: &[("50", "50%"), ("60", "60%"), ("70", "70%"), ("80", "80%"), ("90", "90%"), ("100", "100%"), ("110", "110%"), ("120", "120%"), ("130", "130%"), ("140", "140%"), ("150", "150%")],
        first: Some("LARP_PANEL_SCALE"),
    },
    Start {
        key: "panel_corner",
        store: Store::Menu,
        values: &[
            ("top-left", "look.corner.top_left"),
            ("top-right", "look.corner.top_right"),
            ("bottom-left", "look.corner.bottom_left"),
            ("bottom-right", "look.corner.bottom_right"),
            ("below-status-bars", "look.corner.below_status_bars"),
        ],
        first: Some("LARP_PANEL_CORNER"),
    },
    Start {
        key: "panel_opacity",
        store: Store::Menu,
        values: &[("50", "50%"), ("0", "0%"), ("25", "25%"), ("75", "75%"), ("100", "100%")],
        first: Some("LARP_PANEL_OPACITY"),
    },
    Start {
        key: "panel_color",
        store: Store::Menu,
        values: &[("black", "look.color.black"), ("plum", "look.color.plum"), ("graphite", "look.color.graphite"), ("navy", "look.color.navy"), ("petrol", "look.color.petrol"), ("forest", "look.color.forest"), ("wine", "look.color.wine"), ("violet", "look.color.violet"), ("brown", "look.color.brown"), ("midnight", "look.color.midnight")],
        first: Some("LARP_PANEL_COLOR"),
    },
    Start { key: "panel_small_detail", store: Store::Menu, values: ON_OFF, first: Some("LARP_PANEL_SMALL_DETAIL") },
    Start {
        key: "display_mode",
        store: Store::Menu,
        values: &[("windowed", "look.display.windowed"), ("borderless", "look.display.borderless")],
        first: Some("LARP_DISPLAY_MODE"),
    },
    Start { key: "stretch", store: Store::Menu, values: OFF_ON, first: Some("LARP_STRETCH") },
    Start {
        key: "stream_budget",
        store: Store::Menu,
        values: &[("", "menu.value.default"), ("2000", "2000 MB"), ("3000", "3000 MB"), ("4000", "4000 MB"), ("5000", "5000 MB"), ("6000", "6000 MB")],
        first: Some("--stream-budget"),
    },
    Start {
        key: "card_budget",
        store: Store::Menu,
        values: &[("", "menu.value.default"), ("4096", "4096 MB"), ("6144", "6144 MB"), ("8192", "8192 MB"), ("10240", "10240 MB"), ("12288", "12288 MB")],
        first: Some("--card-budget"),
    },
    Start {
        key: "graphics_preset",
        store: Store::Menu,
        values: &[
            ("performance", "menu.choice.performance"),
            ("restore", "look.preset.performance.restore"),
        ],
        first: None,
    },
    // The people and the cars of the world, scaled where the title reads their densities
    // (`crate::population`): at once where its getters are hooked, and on a build of the
    // title they are not known for the rows say that they change nothing ([`Density::hooked`]).
    Start { key: "crowd_density", store: Store::Menu, values: DENSITIES, first: Some("LARP_CROWD_DENSITY") },
    Start { key: "traffic_density", store: Store::Menu, values: DENSITIES, first: Some("LARP_TRAFFIC_DENSITY") },
    // A Mac's own rows (docs/macos.md, "The menu's Mac tab"): shown there alone ([`start`]).
    // Host ray tracing is D3DMetal's to give, when the process starts: `tools/macos/larp.sh`
    // reads the row from the menu's file before it starts Wine.
    Start { key: "mac_ray_tracing", store: Store::Menu, values: OFF_ON, first: Some("D3DM_SUPPORT_DXR") },
    Start {
        key: "mac_ambient",
        store: Store::Menu,
        values: &[("estimate", "look.mac.ambient.estimate"), ("constant", "look.mac.ambient.constant"), ("0", "menu.choice.off")],
        first: Some("LARP_AMBIENT"),
    },
    Start { key: "mac_rays_reflections", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_probes", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_gathers", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_sun_shadows", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_local_shadows", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_distant_shadows", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_cache_shadows", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_screen_shadows", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_laser_shadows", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
    Start { key: "mac_rays_others", store: Store::Menu, values: RAYS, first: Some("LARP_RT_MISS") },
];

/// The row of start option `key`, where it is shown: a Mac's rows (`mac_`)
/// only under Wine on macOS, and its rays' rows only while both forms of
/// the trace programs are made (`larp_gpu::shader_replace::rays_switch_live`:
/// with host ray tracing), as there is nothing to switch otherwise.
pub(super) fn start(key: &str) -> Option<usize> {
    if !shown(key, larp_core::host::on_macos(), larp_gpu::shader_replace::rays_switch_live) {
        return None;
    }
    STARTS.iter().position(|s| s.key == key)
}

/// Whether start option `key` has a row on this host ([`start`]).
fn shown(key: &str, mac: bool, rays_live: impl FnOnce() -> bool) -> bool {
    if !key.starts_with("mac_") {
        return true;
    }
    mac && (!key.starts_with("mac_rays_") || rays_live())
}

/// What a kept value of a rays' row asks of its family: every ray a miss
/// (`Some(true)`), traced (`Some(false)`), or as `LARP_RT_MISS` has it.
pub fn rays_asked(value: &str) -> Option<bool> {
    match value {
        "miss" => Some(true),
        "traced" => Some(false),
        _ => None,
    }
}

/// Which of the world's two densities a row sets (`crate::population`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Density {
    Crowd,
    Traffic,
}

/// The density start option `key` sets, if it is one of the two rows.
pub(super) fn density(key: &str) -> Option<Density> {
    match key {
        "crowd_density" => Some(Density::Crowd),
        "traffic_density" => Some(Density::Traffic),
        _ => None,
    }
}

impl Density {
    /// Whether the title's getters of this density are hooked. Only then does its row change
    /// anything, and then at once: the hooks read the scale at every call. They are placed at
    /// the start in every run of a build of the title they are known for (`apps/larp`
    /// `hooks.rs` `population`); on another build the row is kept and does nothing.
    pub(super) fn hooked(self) -> bool {
        match self {
            Density::Crowd => crate::population::crowd_hooked(),
            Density::Traffic => crate::population::traffic_hooked(),
        }
    }

    /// The scale the hooks multiply by from now on (`None`: the title's own density).
    fn set(self, scale: Option<f32>) {
        match self {
            Density::Crowd => crate::population::set_crowd(scale),
            Density::Traffic => crate::population::set_traffic(scale),
        }
    }
}

/// The scale a density row's kept value stands for: its percentage, read as the rows'
/// variables are (`crate::population::parse_scale`). `None` for what is no such value.
pub(super) fn density_scale(value: &str) -> Option<f32> {
    crate::population::parse_scale(&format!("{value}%"))
}

/// What a density row's kept value gives the row's variable at the start (`larp run`, which
/// sets each start option's variable from the menu's file where the environment leaves it):
/// its percentage. Nothing for the title's own density, which is the hooks' without being
/// asked, and for a value that is none of the row's.
pub fn density_asked(kept: &str) -> Option<&'static str> {
    DENSITIES.iter().skip(1).find(|(value, _)| *value == kept).map(|&(_, percent)| percent)
}

/// A density row whose variable names no choice of the row's: a scale between them or above
/// (`60%`, `1.5`) is shown as it is, at the choice nearest to it, and with a value that is
/// no scale the start refused the variable, so the density is the title's own.
fn off_the_choices(o: &Start, scale: Option<f32>) -> Selection {
    let Some(scale) = scale else {
        return Selection { index: default_of(o), custom: None };
    };
    let (index, _) = o.values.iter().enumerate()
        .map(|(i, (value, _))| (i, (density_scale(value).expect("a density choice is a percentage") - scale).abs()))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("density choices");
    Selection { index, custom: Some(scale) }
}

/// A value between a row's choices as it is shown: a density as its percentage, the mouse's
/// sensitivity as the number it is.
pub(super) fn custom_name(o: &Start, custom: f32) -> String {
    if density(o.key).is_some() {
        format!("{}%", (custom * 100.0).round())
    } else {
        custom.to_string()
    }
}

/// What C's `atoi` makes of `text`, which is how D3DMetal reads its switches: blanks, a sign,
/// then digits up to the first character that is none; 0 where there is no digit.
fn atoi(text: &str) -> i64 {
    let text = text.trim_start();
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let n = digits
        .bytes()
        .take_while(u8::is_ascii_digit)
        .fold(0i64, |n, d| n.saturating_mul(10).saturating_add(i64::from(d - b'0')));
    if negative { -n } else { n }
}

/// The path of Apple's D3DMetal to the card that its switch `D3DM_MTL4` with the value `asked`
/// names: Metal 3 for anything `atoi` makes 0 of, else Metal 4. `None` where the variable is
/// not set: D3DMetal then chooses by itself (4.0 beta 3, `D3DMDevice::MTL4OptionEnabled`:
/// Metal 4 from macOS 27 on, unless the user's global default `D3DM_MTL4` says no; on an older
/// macOS its Metal 3 path is the only one). The menu has no row for it: on its Metal 3 path
/// the title stood still after minutes in the world (docs/macos.md, 4.24), and the variable
/// is there for whoever tries it again.
fn metal_asked(asked: Option<&str>) -> Option<&'static str> {
    asked.map(|v| if atoi(v) == 0 { "Metal 3" } else { "Metal 4" })
}

/// The path this run asked D3DMetal for ([`metal_asked`]), if it asked: for the log.
pub fn metal_now() -> Option<&'static str> {
    metal_asked(std::env::var("D3DM_MTL4").ok().as_deref())
}

/// A value's name as shown.
pub(super) fn name(text: &'static str) -> &'static str {
    larp_core::i18n::lookup(text).unwrap_or(text)
}

/// The restart hint for a vehicle edit depends on whether its hook was installed. A density
/// is changed at once where its getters are hooked; where they are not, the next start does
/// not change it either, and the row's note says so in the hint's place.
pub(super) fn live_now(o: &Start) -> bool {
    match o.store {
        Store::VehicleAutoCenter => crate::vehicle::auto_center_hook_active(),
        Store::Sensitivity | Store::InvertY | Store::WheelInvert => true,
        Store::Menu => matches!(
            o.key,
            "display_mode" | "graphics_preset" | "ds_trigger_strength" | "ds_lightbar" | "haptics_gain"
        ) || o.key.starts_with("panel_")
            || (o.key == "ds_haptics" && crate::modules::gameinput::dualsense_haptics_live())
            || density(o.key).is_some_and(Density::hooked),
    }
}

pub(super) struct Selection {
    /// Where to open the chooser, even when the live value falls between presets.
    pub(super) index: usize,
    pub(super) custom: Option<f32>,
}

impl Selection {
    pub(super) fn selected(&self, index: usize) -> bool {
        self.custom.is_none() && self.index == index
    }
}

/// Read the active value once for both the label and the chooser.
pub(super) fn selection(s: &State, i: usize) -> Selection {
    let o = &STARTS[i];
    if fixed(i)
        && let Some(raw) = o.first.and_then(first_raw)
    {
        if let Some(index) = match_first_value(o, &raw) {
            return Selection { index, custom: None };
        }
        // A density's variable takes more than the row offers (`60%`, `1.5`).
        if density(o.key).is_some() {
            return off_the_choices(o, crate::population::parse_scale(&raw));
        }
    }
    let index = match o.store {
        Store::Sensitivity => {
            let sens = mouse::look_sensitivity();
            let (index, distance) = o.values.iter().enumerate()
                .map(|(i, (value, _))| (i, (value.parse::<f32>().expect("numeric sensitivity choice") - sens).abs()))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .expect("sensitivity presets");
            return Selection { index, custom: (distance != 0.0).then_some(sens) };
        }
        Store::InvertY => usize::from(mouse::look_invert_y()),
        Store::WheelInvert => usize::from(mouse::wheel_invert()),
        Store::VehicleAutoCenter => {
            let value = mouse::vehicle_auto_center_mode().ini_value();
            o.values.iter().position(|&(v, _)| v == value).unwrap_or(0)
        }
        Store::Menu if o.key == "graphics_preset" => usize::from(performance_backup_available(s)),
        Store::Menu if o.key == "panel_shown" => larp_gpu::overlay::perf::size() as usize,
        Store::Menu => menu::value(s, o.key)
            .and_then(|k| o.values.iter().position(|(v, _)| *v == k))
            .unwrap_or_else(|| default_of(o)),
    };
    Selection { index, custom: None }
}

/// The preset index used by menu navigation and settings import/export.
pub(super) fn current(s: &State, i: usize) -> usize {
    selection(s, i).index
}

/// The raw value supplied by the command line or environment for `first`, if any.
fn first_raw(first: &str) -> Option<String> {
    if first.starts_with("--") {
        cli_arg_value(std::env::args(), first)
    } else {
        std::env::var(first).ok().filter(|v| !v.trim().is_empty())
    }
}

/// Extracts the value of `--flag=VALUE` or `--flag VALUE` from an argument list.
fn cli_arg_value<I: IntoIterator<Item = String>>(args: I, flag: &str) -> Option<String> {
    let prefix = format!("{flag}=");
    let mut it = args.into_iter();
    while let Some(arg) = it.next() {
        if let Some(rest) = arg.strip_prefix(&prefix) {
            return Some(rest.to_owned());
        }
        if arg == flag {
            return it.next();
        }
    }
    None
}

/// Maps a raw environment-variable or command-line value for `o` onto its index
/// in `o.values`, handling the aliases accepted by the option's runtime reader.
fn match_first_value(o: &Start, raw: &str) -> Option<usize> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    let find = |needle: &str| o.values.iter().position(|(v, _)| v.eq_ignore_ascii_case(needle));

    // `LARP_NO_ADVISOR` is inverted relative to the `advisor` on/off row.
    if o.key == "advisor" {
        return match lower.as_str() {
            "1" | "true" | "on" | "yes" => find("0"),
            "0" | "false" | "off" | "no" => find("1"),
            _ => None,
        };
    }

    // A density's variable is a percentage or a factor (`50%`, `0.5`), and the row keeps the
    // percentage's number: `50` there is a factor of fifty, which the start refuses.
    if density(o.key).is_some() {
        let scale = crate::population::parse_scale(trimmed)?;
        return o.values.iter().position(|(v, _)| density_scale(v) == Some(scale));
    }

    if let Some(idx) = find(&lower) {
        return Some(idx);
    }

    match o.key {
        "fg_backend" => match lower.as_str() {
            "sl" => find("streamline"),
            "larp" => find("ngx"),
            _ => None,
        },
        "perf_overlay" => match lower.as_str() {
            "medium" | "on" | "true" | "yes" => find("1"),
            "small" => find("mini"),
            "off" | "false" | "no" => find("0"),
            _ => None,
        },
        "controls" => match lower.as_str() {
            "kbm" | "mouse" | "keyboard" => find("mnk"),
            "gamepad" | "controller" => find("pad"),
            _ => None,
        },
        "prompts" => match lower.as_str() {
            "switch" | "switch-pro" => find("nintendo"),
            "ps" | "ps5" | "dualsense" => find("playstation"),
            "mnk" | "kbm" | "keyboard" => find("keys"),
            _ => None,
        },
        "panel_scale" | "panel_opacity" => find(lower.trim_end_matches('%').trim()),
        "panel_corner" => find(&lower.replace('_', "-")),
        "sensitivity" => {
            let parsed = lower.parse::<f32>().ok()?;
            o.values
                .iter()
                .position(|(v, _)| v.parse::<f32>().ok().is_some_and(|cand| (cand - parsed).abs() < 1e-4))
        }
        _ => match lower.as_str() {
            "true" | "on" | "yes" => find("1"),
            "false" | "off" | "no" => find("0"),
            _ => None,
        },
    }
}

/// The value an option has when the file has none: the first, but for the panels' size, whose
/// default (100 %) is in the middle so that smaller sizes come before it.
fn default_of(o: &Start) -> usize {
    if o.key == "panel_scale" { o.values.iter().position(|(v, _)| *v == "100").unwrap_or(0) } else { 0 }
}

/// Whether what goes first (the environment, the command line) fixes the option.
pub(super) fn fixed(i: usize) -> bool {
    match STARTS[i].first {
        Some(first) if first.starts_with("--") => std::env::args().any(|a| a == first || a.starts_with(&format!("{first}="))),
        Some(var) => env_chooses(std::env::var_os(var).as_deref()) && !SET_BY_MENU.lock().unwrap_or_else(|e| e.into_inner()).contains(&var),
        None => false,
    }
}

/// Whether a start option's variable, of the value `value`, chooses for it:
/// set and not blank. Every reader of these variables takes a blank value
/// (cmd keeps the space of `set LARP_CONTROLS= && ...`) as unset, so it
/// neither fixes the option here nor keeps `larp run` from taking the
/// menu's choice. A value that is not text (`to_str` fails: invalid UTF-8,
/// or on Windows unpaired surrogates) chooses nothing either, as the
/// `env::var` readers take it as unset -- lossily decoding it would fix the
/// row from junk (e.g. `LARP_FG_BACKEND=\xFF`) the runtime never reads.
pub fn env_chooses(value: Option<&std::ffi::OsStr>) -> bool {
    value.and_then(|v| v.to_str()).is_some_and(|v| !v.trim().is_empty())
}

/// The variables `larp run` set from the menu's file (not fixed by the user).
static SET_BY_MENU: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

/// Notes that `var` was set from the menu's file at the start.
pub fn set_by_menu(var: &'static str) {
    SET_BY_MENU.lock().unwrap_or_else(|e| e.into_inner()).push(var);
}

/// A start option set to its value `to` and kept.
pub(super) fn set(s: &mut State, i: usize, to: usize) {
    let o = &STARTS[i];
    let value = o.values[to].0;
    if o.key == "panel_shown" {
        // At once and not kept: the panel at the start is `perf_overlay`'s.
        larp_gpu::overlay::perf::set_size(larp_gpu::overlay::perf::Size::of(to as u32));
        println!("settings       menu: panel_shown -> {}", name(o.values[to].1));
        return;
    }
    let saved = match o.store {
        Store::Sensitivity => Some(mouse::set_sensitivity(value.parse().expect("numeric sensitivity choice"))),
        Store::InvertY => Some(mouse::set_invert_y(value == "1")),
        Store::WheelInvert => Some(mouse::set_wheel_invert(value == "1")),
        Store::VehicleAutoCenter => Some(mouse::set_vehicle_auto_center_mode(
            mouse::AutoCenterMode::parse(value).expect("vehicle auto-center choice"),
        )),
        Store::Menu => None,
    };
    if let Some(result) = saved {
        match result {
            Ok(_) => println!(
                "settings       menu: {} -> {}{}", o.key, name(o.values[to].1),
                if live_now(o) { "" } else { " at the next start" }
            ),
            Err(e) => {
                let note = format!("Could not save controls.ini ({e}).");
                println!("settings       menu: {note}");
                s.menu.note = Some(note);
            }
        }
        return;
    }
    menu::set_value(s, o.key, (to != default_of(o) && !value.is_empty()).then_some(value));
    if o.key.starts_with("panel_") {
        // At once: the panels read it at their next painting.
        larp_gpu::overlay::panels::set(o.key, value);
        println!("settings       menu: {} -> {}", o.key, name(o.values[to].1));
        return;
    }
    if o.key == "display_mode" {
        // Also at once, as Alt+Enter does.
        let now = larp_gpu::set_borderless(value == "borderless");
        println!("settings       menu: display_mode -> {}{}", name(o.values[to].1), if now { "" } else { " at the next start" });
        return;
    }
    if let Some(family) = o.key.strip_prefix("mac_rays_") {
        // At once: each dispatch asks which of a program's two forms runs.
        larp_gpu::shader_replace::set_trace_family(family, rays_asked(value));
        println!("settings       menu: {} -> {}", o.key, name(o.values[to].1));
        return;
    }
    if let Some(which) = density(o.key) {
        // At once where the title's getters are hooked: the hooks read the scale at every call.
        // Kept all the same on a build with no hooks for it, where it changes nothing.
        which.set(density_scale(value));
        println!(
            "settings       menu: {} -> {}{}",
            o.key,
            name(o.values[to].1),
            if which.hooked() { "" } else { " (kept; no hooks for this title build, nothing changes)" }
        );
        return;
    }
    if o.key == "mac_ambient" {
        // At once, where the stand-in was wanted at the start.
        larp_gpu::ambient_from_menu(value);
        println!("settings       menu: mac_ambient -> {}", name(o.values[to].1));
        return;
    }
    if o.key == "ds_trigger_strength" {
        crate::modules::gameinput::set_dualsense_trigger_intensity(value);
        println!("settings       menu: ds_trigger_strength -> {}", name(o.values[to].1));
        return;
    }
    if o.key == "ds_lightbar" {
        crate::modules::gameinput::set_dualsense_lightbar((value != "dynamic").then_some(value));
        println!("settings       menu: ds_lightbar -> {}", name(o.values[to].1));
        return;
    }
    if o.key == "ds_haptics" {
        let now = crate::modules::gameinput::set_dualsense_haptics(value);
        println!(
            "settings       menu: ds_haptics -> {}{}",
            name(o.values[to].1),
            if now { "" } else { " at the next start" }
        );
        return;
    }
    if o.key == "haptics_gain" {
        if let Ok(db) = value.parse::<f32>() {
            crate::modules::gameinput::set_dualsense_haptics_gain_db(db);
        }
        println!("settings       menu: haptics_gain -> {}", name(o.values[to].1));
        return;
    }
    println!("settings       menu: {} at the next start -> {}", o.key, name(o.values[to].1));
}

/// Alt+Enter switched the window (`larp_gpu::on_alt_enter`): the display
/// mode is kept as the menu's row keeps it, so the row shows what is on the
/// screen and the next start opens in it. Nothing is kept while the
/// environment or the command line fixes the option, as it goes first at the
/// next start anyway.
pub(super) fn alt_enter_switched(s: &mut State, borderless: bool) {
    let Some(i) = STARTS.iter().position(|o| o.key == "display_mode") else {
        return;
    };
    if fixed(i) {
        return;
    }
    let o = &STARTS[i];
    let wanted = if borderless { "borderless" } else { "windowed" };
    let to = o.values.iter().position(|(v, _)| *v == wanted).unwrap_or(0);
    if current(s, i) == to {
        return;
    }
    menu::set_value(s, o.key, (to != 0).then_some(o.values[to].0));
    println!("settings       Alt+Enter: display_mode -> {} (kept for the next start)", name(o.values[to].1));
}

const PERFORMANCE_SETTINGS: &[(&str, &str)] = &[
    ("upscaler_mode", "ultra performance"),
    ("texture_detail", "2 levels down"),
];
const PERFORMANCE_BACKUP_MARKER: &str = "performance_preset_backup";

fn performance_backup_key(key: &str) -> String {
    format!("{PERFORMANCE_BACKUP_MARKER}_{key}")
}

pub(super) fn performance_backup_available(s: &State) -> bool {
    menu::value(s, PERFORMANCE_BACKUP_MARKER).as_deref() == Some("1")
}

/// Apply only the two graphics options with a documented, direct performance
/// trade-off. Save their previous values in menu_style.ini for later restore.
pub(super) fn apply_performance_preset(s: &mut State) {
    let had_backup = performance_backup_available(s);
    let targets: Vec<(usize, &str, super::Pick)> = PERFORMANCE_SETTINGS
        .iter()
        .filter_map(|&(key, value)| {
            let index = s.opts.iter().position(|o| o.def.key == key)?;
            let opt = &s.opts[index];
            if opt.env.is_some() {
                return None;
            }
            Some((index, key, super::parse(opt.def, value)?))
        })
        .collect();

    if targets.is_empty() {
        s.menu.note = Some(larp_core::i18n::text("look.preset.performance.fixed").to_owned());
        return;
    }

    if !had_backup {
        for &(index, key, _) in &targets {
            let opt = &s.opts[index];
            let previous = opt.wanted.map_or_else(
                || "default".to_owned(),
                |i| opt.def.choices[i].text.to_owned(),
            );
            menu::set_value(s, &performance_backup_key(key), Some(&previous));
        }
        menu::set_value(s, PERFORMANCE_BACKUP_MARKER, Some("1"));
    }

    for (index, _, value) in targets {
        menu::change(s, index, value);
    }
    s.menu.note = Some(larp_core::i18n::text("look.preset.performance.applied").to_owned());
}

/// Restore the exact values captured before the first preset application.
pub(super) fn restore_performance_preset(s: &mut State) {
    if !performance_backup_available(s) {
        s.menu.note = Some(larp_core::i18n::text("look.preset.performance.no_backup").to_owned());
        return;
    }

    let previous: Vec<(usize, super::Pick)> = PERFORMANCE_SETTINGS
        .iter()
        .filter_map(|&(key, _)| {
            let value = menu::value(s, &performance_backup_key(key))?;
            let index = s.opts.iter().position(|o| o.def.key == key)?;
            Some((index, super::parse(s.opts[index].def, &value)?))
        })
        .collect();

    for (index, value) in previous {
        menu::change(s, index, value);
    }
    for &(key, _) in PERFORMANCE_SETTINGS {
        menu::set_value(s, &performance_backup_key(key), None);
    }
    menu::set_value(s, PERFORMANCE_BACKUP_MARKER, None);
    s.menu.note = Some(larp_core::i18n::text("look.preset.performance.restored").to_owned());
}

pub(super) fn toggle_performance_preset(s: &mut State) {
    if performance_backup_available(s) {
        restore_performance_preset(s);
    } else {
        apply_performance_preset(s);
    }
}

// ---------------------------------------------------------------- restart

/// What a restart from the menu gives the new run of the variables the launcher decides on a
/// Mac (`tools/macos/larp.sh`): each with its value there, or `None` where it is taken out, and
/// the names the launcher's own list (`LARP_SET_BY_LAUNCHER`) then holds.
///
/// The new run cannot read these from the menu's file by itself as it reads the layer's own
/// start options: D3DMetal takes `D3DM_SUPPORT_DXR` when its process starts, before any code
/// of the layer's runs, and the launcher is not run again by a restart from the menu. So the
/// restart decides them as the launcher would, from the row as it is kept now (`ray_tracing`:
/// the row `mac_ray_tracing` is on), and only those the launcher set of its own accord
/// (`named`): one the user fixed in the environment stays as it is. `now` is a variable's
/// value in this run.
///
/// - `D3DM_SUPPORT_DXR`, the launcher's: 1 or 0 as the row says.
/// - `LARP_RT_MISS`, the launcher's (it names it on a Wine whose loader is signed): 0, every
///   ray traced, with host ray tracing, else not set.
/// - `LARP_ALLOW_NO_RT`: 1 without host ray tracing, where it is not set, as the launcher gives
///   it: the layer stops on a device with no ray tracing otherwise.
///
/// Left as they were (taken out of the new run's environment with the variables `larp run`
/// set from the menu's file), the layer's side of them was gone while D3DMetal's stayed: a run
/// restarted from the menu had host ray tracing from D3DMetal and the layer's programs for a
/// host without it (the reflections' rays all missing), and no row of these applied.
fn mac_restart(
    named: &[&str],
    now: impl Fn(&str) -> Option<String>,
    ray_tracing: bool,
) -> (Vec<(&'static str, Option<&'static str>)>, String) {
    let mut vars = Vec::new();
    let traced = if named.contains(&"D3DM_SUPPORT_DXR") {
        vars.push(("D3DM_SUPPORT_DXR", Some(if ray_tracing { "1" } else { "0" })));
        ray_tracing
    } else {
        now("D3DM_SUPPORT_DXR").is_some_and(|v| v.trim() == "1")
    };
    if named.contains(&"LARP_RT_MISS") {
        vars.push(("LARP_RT_MISS", traced.then_some("0")));
    }
    if !traced && now("LARP_ALLOW_NO_RT").is_none() {
        vars.push(("LARP_ALLOW_NO_RT", Some("1")));
    }
    (vars, named.join(" "))
}

/// The name a variable of the PC's environment has that CrossOver's Wine puts into the host's
/// environment of a new process (its `__CX_UNIX_` prefix; with an empty value the host's
/// variable is taken out). A process Wine starts gets the host environment of the one that
/// starts it, not its PC environment, and D3DMetal reads the host's.
fn host_variable(var: &str) -> String {
    format!("__CX_UNIX_{var}")
}

/// Starts larp again with the same command line and ends this run. The
/// variables `larp run` set from the menu's file are left out, so the new
/// run reads that file again; on a Mac those the launcher decides are
/// decided again from the rows ([`mac_restart`]). False if the new run could
/// not be started.
pub(super) fn restart(s: &State) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut cmd = std::process::Command::new(exe);
    cmd.args(std::env::args_os().skip(1));
    let mut decided: Vec<(&'static str, Option<&'static str>)> = Vec::new();
    if larp_core::host::on_macos() {
        let named = std::env::var("LARP_SET_BY_LAUNCHER").unwrap_or_default();
        let named: Vec<&str> = named.split_whitespace().collect();
        let (vars, names) = mac_restart(
            &named,
            |var| std::env::var(var).ok(),
            menu::value(s, "mac_ray_tracing").as_deref() == Some("1"),
        );
        cmd.env("LARP_SET_BY_LAUNCHER", names);
        decided = vars;
    }
    for var in SET_BY_MENU.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        if !decided.iter().any(|(d, _)| d == var) {
            cmd.env_remove(var);
        }
    }
    for &(var, value) in &decided {
        match value {
            Some(value) => cmd.env(var, value),
            None => cmd.env_remove(var),
        };
        // D3DMetal's own are read from the host's environment.
        if var.starts_with("D3DM_") {
            cmd.env(host_variable(var), value.unwrap_or(""));
        }
    }
    match cmd.spawn() {
        Ok(_) => {
            let said: Vec<String> = decided.iter().map(|(var, value)| format!("{var}={}", value.unwrap_or("(not set)"))).collect();
            if said.is_empty() {
                println!("settings       menu: restarting");
            } else {
                println!("settings       menu: restarting, with {} for the new run", said.join(", "));
            }
            crate::playtime::checkpoint();
            crate::modules::gameinput::shutdown();
            std::process::exit(0);
        }
        Err(e) => {
            println!("settings       menu: restart not started ({e})");
            false
        }
    }
}

// ------------------------------------------------------------ shader heap

/// NVIDIA's shader heap for larp.exe as read at the start: none if it
/// could not be read (no NVIDIA driver), else the profile's size in MiB
/// (none: the driver's default, 512).
static HEAP: Mutex<Option<Option<u32>>> = Mutex::new(None);

/// The shader heap as `larp run` read it at the start; said in the log, as
/// device-removed reports need it (the driver's 512 MiB default is a known
/// cause of 0x887A0005, #2925).
pub fn shader_heap_is(read: Option<Option<u32>>) {
    if let Some(line) = heap_line(read) {
        println!("nvidia         {line}");
    }
    *HEAP.lock().unwrap_or_else(|e| e.into_inner()) = read;
}

/// The log's line for the heap read at the start (`None`: no NVIDIA driver,
/// nothing to say).
fn heap_line(read: Option<Option<u32>>) -> Option<String> {
    Some(match read? {
        None => "shader heap: 512 MiB, the driver's default".to_owned(),
        Some(mb) => format!("shader heap: {mb} MiB, from the driver profile"),
    })
}

pub(super) fn heap() -> Option<Option<u32>> {
    *HEAP.lock().unwrap_or_else(|e| e.into_inner())
}

/// The sizes `larp nv-profile` sets.
pub(super) const HEAPS: [u32; 2] = [1024, 2048];

/// The heap's size asked of `larp nv-profile` in this run, if any.
static ASKED: Mutex<Option<u32>> = Mutex::new(None);

pub(super) fn asked() -> Option<u32> {
    *ASKED.lock().unwrap_or_else(|e| e.into_inner())
}

#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: *mut std::ffi::c_void,
        verb: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}

/// Runs `larp nv-profile --mb <mb>` as Administrator (Windows asks first)
/// for larp.exe and the title's executable. True if it was started.
pub(super) fn set_heap(mb: u32) -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    let mut params = format!("nv-profile --mb {mb}");
    // `larp run <title exe> ...`: the title's executable by its name.
    if let Some(title) = std::env::args().nth(2).as_deref().and_then(|a| std::path::Path::new(a).file_name().map(|n| n.to_string_lossy().into_owned()))
        && title.to_ascii_lowercase().ends_with(".exe")
    {
        params.push_str(&format!(" --exe \"{title}\""));
    }
    let wide = |t: &str| t.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verb, file, params) = (wide("runas"), wide(&exe.to_string_lossy()), wide(&params));
    // SAFETY: zero-ended strings that live through the call; no window.
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), params.as_ptr(), std::ptr::null(), 0) };
    let started = r > 32;
    if started {
        *ASKED.lock().unwrap_or_else(|e| e.into_inner()) = Some(mb);
    }
    println!("settings       menu: shader heap {mb} MiB {}", if started { "asked as Administrator" } else { "not asked (refused)" });
    started
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty or blank variable chooses nothing, as its readers take it:
    /// the menu's choice is used at the start and the row is not shown as
    /// fixed by the environment.
    #[test]
    fn a_blank_variable_leaves_the_choice_to_the_menu() {
        use std::ffi::OsStr;
        for value in [None, Some(""), Some(" "), Some("\t"), Some(" \r")] {
            assert!(!env_chooses(value.map(OsStr::new)), "{value:?}");
        }
        for value in ["pad", " mnk ", "0"] {
            assert!(env_chooses(Some(OsStr::new(value))), "{value:?}");
        }
    }

    /// Non-text garbage chooses nothing, as the `env::var` readers take it
    /// as unset (and `switch::on` reads it as off): lossily decoding
    /// `b"\xFF"` would otherwise fix the row from junk no reader sees.
    #[cfg(unix)]
    #[test]
    fn a_variable_that_is_not_utf8_leaves_the_choice_to_the_menu() {
        use std::os::unix::ffi::OsStrExt;
        for bytes in [&b"\xFF"[..], b"0\xFF", b"pad\xFF", b" \xFF"] {
            let value = OsStr::from_bytes(bytes);
            assert!(value.to_str().is_none(), "{bytes:?} is not text");
            assert!(!env_chooses(Some(value)), "{bytes:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_variable_that_is_not_utf16_text_leaves_the_choice_to_the_menu() {
        use std::os::windows::ffi::OsStringExt;
        // `0` with a lone surrogate in it, a lone surrogate alone, and
        // `pad` with a lone surrogate.
        for wide in [&[0x30, 0xD800][..], &[0xD800][..], &[0x70, 0x61, 0x64, 0xD800][..]] {
            let value = std::ffi::OsString::from_wide(wide);
            assert!(value.to_str().is_none(), "{wide:?} is not text");
            assert!(!env_chooses(Some(&value)), "{wide:?}");
        }
    }

    /// The heap's size reaches the log at the start (#2925), and nothing is
    /// said without an NVIDIA driver.
    #[test]
    fn heap_line_says_the_size_and_nothing_without_an_nvidia_driver() {
        assert_eq!(heap_line(None), None);
        assert_eq!(
            heap_line(Some(None)).as_deref(),
            Some("shader heap: 512 MiB, the driver's default")
        );
        assert_eq!(heap_line(Some(Some(2048))).as_deref(), Some("shader heap: 2048 MiB, from the driver profile"));
    }

    /// A Mac's rows are shown on a Mac alone, and its rays' rows only while
    /// both forms of the trace programs are made; every other row always.
    #[test]
    fn a_macs_rows_are_shown_on_a_mac_and_its_rays_rows_with_both_forms() {
        assert!(shown("stretch", false, || unreachable!("asked for a row that is not a Mac's")));
        assert!(!shown("mac_ray_tracing", false, || true));
        assert!(!shown("mac_rays_probes", false, || true));
        assert!(shown("mac_ray_tracing", true, || false));
        assert!(shown("mac_ambient", true, || false));
        assert!(!shown("mac_rays_probes", true, || false));
        assert!(shown("mac_rays_probes", true, || true));
    }

    /// A restart from the menu decides the launcher's variables again from the rows, leaves
    /// alone what the user fixed, and keeps the layer's side and D3DMetal's side of them one.
    #[test]
    fn a_restart_from_the_menu_decides_the_launchers_variables_as_the_launcher_would() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |var: &str| pairs.iter().find(|(k, _)| *k == var).map(|(_, v)| (*v).to_owned())
        };
        // As the launcher starts it on a signed loader with the ray tracing row on.
        let launched: &[(&str, &str)] = &[("D3DM_SUPPORT_DXR", "1"), ("LARP_RT_MISS", "0")];
        let named = ["D3DM_SUPPORT_DXR", "LARP_RT_MISS"];
        // Nothing changed: the same again.
        let (vars, names) = mac_restart(&named, env(launched), true);
        assert_eq!(vars, [("D3DM_SUPPORT_DXR", Some("1")), ("LARP_RT_MISS", Some("0"))]);
        assert_eq!(names, "D3DM_SUPPORT_DXR LARP_RT_MISS");
        // The ray tracing row turned off: no ray tracing, no rays to trace, and the layer told to run without.
        let (vars, names) = mac_restart(&named, env(launched), false);
        assert_eq!(vars, [("D3DM_SUPPORT_DXR", Some("0")), ("LARP_RT_MISS", None), ("LARP_ALLOW_NO_RT", Some("1"))]);
        assert_eq!(names, "D3DM_SUPPORT_DXR LARP_RT_MISS");
        // What the user fixed in the environment is not the launcher's: left as it is, D3DMetal's
        // path among it (no row decides that one).
        let fixed: &[(&str, &str)] = &[("D3DM_SUPPORT_DXR", "1"), ("D3DM_MTL4", "0"), ("LARP_RT_MISS", "faulting")];
        let (vars, names) = mac_restart(&[], env(fixed), false);
        assert_eq!(vars, []);
        assert_eq!(names, "");
        // A loader with no signature: the launcher names no LARP_RT_MISS, and none is given.
        let unsigned: &[(&str, &str)] = &[("D3DM_SUPPORT_DXR", "0"), ("LARP_ALLOW_NO_RT", "1")];
        let (vars, names) = mac_restart(&["D3DM_SUPPORT_DXR"], env(unsigned), true);
        assert_eq!(vars, [("D3DM_SUPPORT_DXR", Some("1"))]);
        assert_eq!(names, "D3DM_SUPPORT_DXR");
        assert_eq!(host_variable("D3DM_SUPPORT_DXR"), "__CX_UNIX_D3DM_SUPPORT_DXR");
    }

    /// The menu has no row for D3DMetal's path (its Metal 3 path stood still in the world), and
    /// what a run asked D3DMetal for by its own switch is read as D3DMetal reads it.
    #[test]
    fn no_row_chooses_d3dmetals_path_and_a_run_is_read_as_d3dmetal_reads_it() {
        assert!(STARTS.iter().all(|s| s.first != Some("D3DM_MTL4") && s.key != "mac_metal"));
        assert_eq!(metal_asked(None), None);
        assert_eq!(metal_asked(Some("0")), Some("Metal 3"));
        assert_eq!(metal_asked(Some(" 0")), Some("Metal 3"));
        assert_eq!(metal_asked(Some("")), Some("Metal 3"));
        assert_eq!(metal_asked(Some("off")), Some("Metal 3"));
        assert_eq!(metal_asked(Some("1")), Some("Metal 4"));
        assert_eq!(metal_asked(Some("+1")), Some("Metal 4"));
        assert_eq!(metal_asked(Some("-1")), Some("Metal 4"));
        assert_eq!(metal_asked(Some("4")), Some("Metal 4"));
        assert_eq!((atoi("12abc"), atoi("  -7"), atoi("x9"), atoi("")), (12, -7, 0, 0));
    }

    /// Each family of rays the layer switches has its row, with a name and
    /// an account of it, and a rays' row names such a family.
    #[test]
    fn every_family_of_rays_has_a_row_with_its_texts() {
        let families: Vec<&str> = larp_gpu::shader_replace::TRACE_FAMILIES.iter().map(|f| f.0).collect();
        for family in &families {
            let key = format!("mac_rays_{family}");
            let row = STARTS.iter().find(|s| s.key == key).unwrap_or_else(|| panic!("no row {key}"));
            assert_eq!(row.first, Some("LARP_RT_MISS"));
            for text in ["label", "about"] {
                let message = format!("look.start.{key}.{text}");
                assert!(larp_core::i18n::lookup(&message).is_some(), "{message} has no text");
            }
        }
        for row in STARTS.iter().filter_map(|s| s.key.strip_prefix("mac_rays_")) {
            assert!(families.contains(&row), "row mac_rays_{row} names no family");
        }
        assert_eq!(rays_asked("miss"), Some(true));
        assert_eq!(rays_asked("traced"), Some(false));
        assert_eq!(rays_asked("auto"), None);
        assert_eq!(rays_asked(""), None);
    }

    /// The crowd's and the traffic's rows: each with its variable, a name and an account of
    /// it, the title's own density first, and every choice a percentage that is the scale
    /// the hooks are given, at the start through the row's variable and from the row itself.
    #[test]
    fn the_density_rows_have_their_texts_and_choices_that_are_scales() {
        for (key, variable, which) in [
            ("crowd_density", "LARP_CROWD_DENSITY", Density::Crowd),
            ("traffic_density", "LARP_TRAFFIC_DENSITY", Density::Traffic),
        ] {
            let row = STARTS.iter().find(|s| s.key == key).unwrap_or_else(|| panic!("no row {key}"));
            assert_eq!((row.store, row.first), (Store::Menu, Some(variable)), "{key}");
            assert_eq!(density(key), Some(which));
            for text in ["label", "about"] {
                let message = format!("look.start.{key}.{text}");
                assert!(larp_core::i18n::lookup(&message).is_some(), "{message} has no text");
            }
            let scales: Vec<Option<f32>> = row.values.iter().map(|(value, _)| density_scale(value)).collect();
            assert_eq!(scales, [Some(1.0), Some(0.75), Some(0.5), Some(0.25), Some(0.0)], "{key}");
            for (n, &(value, shown)) in row.values.iter().enumerate() {
                // Shown as the percentage it is.
                assert_eq!(shown, format!("{value}%"), "{key}");
                // The title's own is not asked of the variable; every other choice is, as
                // the scale the row itself sets.
                match density_asked(value) {
                    None => assert_eq!(n, 0, "{key} = {value} is given to no variable"),
                    Some(asked) => {
                        assert_ne!(n, 0, "{key}: the title's own density is asked for");
                        assert_eq!(crate::population::parse_scale(asked), density_scale(value), "{key} = {value}");
                    }
                }
            }
        }
        assert_eq!(density("stretch"), None);
        assert_eq!(density_scale("banana"), None);
        assert_eq!(density_asked("60"), None);
        assert_eq!(density_asked(""), None);
        assert!(larp_core::i18n::lookup("look.density.no_hooks").is_some());
    }

    /// A variable's scale that is no choice of the row's is shown as it is, at the choice
    /// nearest to it; with a value the start refuses the density is the title's own.
    #[test]
    fn a_density_off_the_rows_choices_is_shown_as_it_is() {
        let o = STARTS.iter().find(|s| s.key == "crowd_density").expect("crowd_density");
        let at = |raw: &str| {
            let found = off_the_choices(o, crate::population::parse_scale(raw));
            (o.values[found.index].0, found.custom)
        };
        assert_eq!(at("125%"), ("100", Some(1.25)));
        assert_eq!(at("1.5"), ("100", Some(1.5)));
        assert_eq!(at("6.25%"), ("0", Some(0.0625)));
        let (nearest, between) = at("60%");
        assert_eq!(nearest, "50");
        assert!(between.is_some_and(|scale| (scale - 0.6).abs() < 1e-6), "{between:?}");
        assert_eq!(at("banana"), ("100", None));
        assert_eq!(at("50"), ("100", None));
        // No choice is marked as the one in force while the scale is between them.
        let found = off_the_choices(o, Some(1.25));
        assert!((0..o.values.len()).all(|n| !found.selected(n)));

        assert_eq!(custom_name(o, 0.6), "60%");
        assert_eq!(custom_name(o, 1.5), "150%");
        let sensitivity = STARTS.iter().find(|s| s.key == "sensitivity").expect("sensitivity");
        assert_eq!(custom_name(sensitivity, 1.48), "1.48");
    }

    /// A density row's change reaches the scale the hooks read at once and is kept in the
    /// menu's file; the title's own density, the default, is taken out of the file again.
    #[test]
    fn a_density_row_sets_the_scale_at_once_and_keeps_it() {
        let i = STARTS.iter().position(|o| o.key == "traffic_density").expect("traffic_density");
        if fixed(i) {
            return; // LARP_TRAFFIC_DENSITY set where the tests run: the option is fixed
        }
        let _scales = crate::population::test_scales();
        let dir = std::env::temp_dir().join(format!("larp-extra-density-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let mut s = State {
            path: dir.join("settings.ini"),
            file: super::super::file::File::parse(""),
            opts: Vec::new(),
            menu: super::super::menu::Menu::default(),
            manager: None,
            live: false,
            applied: false,
        };
        let half = STARTS[i].values.iter().position(|(v, _)| *v == "50").expect("50%");
        set(&mut s, i, half);
        let scale_half = crate::population::traffic();
        let kept_half = menu::value(&s, "traffic_density");
        let shown_half = current(&s, i);
        let file_half = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        set(&mut s, i, 0);
        let scale_own = crate::population::traffic();
        let kept_own = menu::value(&s, "traffic_density");
        let shown_own = current(&s, i);
        let file_own = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(scale_half, 0.5);
        assert_eq!(kept_half.as_deref(), Some("50"));
        assert_eq!(shown_half, half);
        assert!(file_half.contains("traffic_density = 50"), "{file_half:?}");
        assert_eq!(scale_own, 1.0);
        assert_eq!(kept_own, None);
        assert_eq!(shown_own, 0);
        assert!(!file_own.contains("traffic_density"), "{file_own:?}");
    }

    #[test]
    fn performance_preset_only_uses_known_picture_settings() {
        for &(key, value) in PERFORMANCE_SETTINGS {
            let setting = larp_game::settings::SETTINGS
                .iter()
                .find(|setting| setting.key == key)
                .unwrap();
            assert_eq!(
                setting.page,
                larp_game::settings::Page::Picture,
                "{key} must remain a tested picture setting"
            );
            assert!(super::super::parse(setting, value).is_some(), "{key} must offer {value}");
        }
    }

    /// Alt+Enter keeps the mode it switched to in the menu's file, the way
    /// the menu's row does: borderless written, windowed (the default) taken
    /// out, and a switch to what is already kept writes nothing.
    #[test]
    fn alt_enter_keeps_the_display_mode_for_the_next_start() {
        if fixed(STARTS.iter().position(|o| o.key == "display_mode").expect("display_mode")) {
            return; // LARP_DISPLAY_MODE set where the tests run: the option is fixed
        }
        let dir = std::env::temp_dir().join(format!("larp-extra-alt-enter-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let mut s = State {
            path: dir.join("settings.ini"),
            file: super::super::file::File::parse(""),
            opts: Vec::new(),
            menu: super::super::menu::Menu::default(),
            manager: None,
            live: false,
            applied: false,
        };
        let kept = |s: &State| menu::value(s, "display_mode");
        alt_enter_switched(&mut s, true);
        let after_on = kept(&s);
        let file_on = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        alt_enter_switched(&mut s, true);
        let after_again = kept(&s);
        alt_enter_switched(&mut s, false);
        let after_off = kept(&s);
        let file_off = std::fs::read_to_string(dir.join("menu_style.ini")).unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(after_on.as_deref(), Some("borderless"));
        assert!(file_on.contains("display_mode = borderless"), "{file_on:?}");
        assert_eq!(after_again.as_deref(), Some("borderless"));
        assert_eq!(after_off, None);
        assert!(!file_off.contains("display_mode"), "{file_off:?}");
    }

    #[test]
    fn every_start_option_has_a_default_first_and_distinct_values() {
        for o in STARTS {
            let mut seen: Vec<&str> = Vec::new();
            for (v, _) in o.values {
                assert!(!seen.contains(v), "{}: {v} twice", o.key);
                seen.push(v);
            }
        }
    }

    #[test]
    fn env_and_cli_values_map_to_start_option_choices() {
        let by_key = |k: &str| &STARTS[start(k).unwrap_or_else(|| panic!("missing start {k}"))];
        let val = |k: &str, raw: &str| {
            let o = by_key(k);
            match_first_value(o, raw).map(|idx| o.values[idx].0)
        };

        assert_eq!(val("fg_backend", "streamline"), Some("streamline"));
        assert_eq!(val("fg_backend", " STREAMLINE "), Some("streamline"));
        assert_eq!(val("fg_backend", "sl"), Some("streamline"));
        assert_eq!(val("fg_backend", "ngx"), Some("ngx"));
        assert_eq!(val("fg_backend", "larp"), Some("ngx"));
        assert_eq!(val("fg_backend", "unknown"), None);

        for raw in ["nintendo", "switch", "switch-pro", " SWITCH-PRO "] {
            assert_eq!(val("prompts", raw), Some("nintendo"), "{raw}");
        }
        assert_eq!(val("prompts", "auto"), Some("auto"));
        assert_eq!(val("prompts", "xbox"), Some("xbox"));
        assert_eq!(val("prompts", "ps5"), Some("playstation"));
        assert_eq!(val("prompts", "keyboard"), Some("keys"));

        assert_eq!(val("advisor", "1"), Some("0"));
        assert_eq!(val("advisor", "true"), Some("0"));
        assert_eq!(val("advisor", "0"), Some("1"));
        assert_eq!(val("advisor", "off"), Some("1"));

        assert_eq!(val("mfg_unlocker", "1"), Some("1"));
        assert_eq!(val("mfg_unlocker", "true"), Some("1"));
        assert_eq!(val("perf_overlay", "medium"), Some("1"));
        assert_eq!(val("perf_overlay", "small"), Some("mini"));
        assert_eq!(val("panel_scale", "120%"), Some("120"));
        assert_eq!(val("panel_corner", "top_right"), Some("top-right"));
        assert_eq!(val("sensitivity", "1.0"), Some("1"));
        assert_eq!(val("stream_budget", "4000"), Some("4000"));

        // A density's variable is a percentage or a factor, as its reader takes it.
        assert_eq!(val("crowd_density", "50%"), Some("50"));
        assert_eq!(val("crowd_density", "0.5"), Some("50"));
        assert_eq!(val("crowd_density", " 75 % "), Some("75"));
        assert_eq!(val("traffic_density", "0"), Some("0"));
        assert_eq!(val("traffic_density", "1"), Some("100"));
        assert_eq!(val("traffic_density", "100%"), Some("100"));
        // `50` is a factor of fifty, which the start refuses: not the row's 50%.
        assert_eq!(val("crowd_density", "50"), None);
        assert_eq!(val("crowd_density", "60%"), None);
        assert_eq!(val("traffic_density", "on"), None);

        let args = |s: &[&str]| s.iter().map(|v| (*v).to_owned()).collect::<Vec<_>>();
        assert_eq!(
            cli_arg_value(args(&["larp", "run", "--stream-budget=4000"]), "--stream-budget").as_deref(),
            Some("4000")
        );
        assert_eq!(
            cli_arg_value(args(&["larp", "run", "--card-budget", "8192"]), "--card-budget").as_deref(),
            Some("8192")
        );
    }

    #[test]
    fn current_shows_env_override_when_fixed_by_environment() {
        let fg_idx = start("fg_backend").expect("fg_backend");
        let dir = std::env::temp_dir().join(format!("larp-extra-env-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let s = State {
            path: dir.join("settings.ini"),
            file: super::super::file::File::parse(""),
            opts: Vec::new(),
            menu: super::super::menu::Menu::default(),
            manager: None,
            live: false,
            applied: false,
        };

        let prev = std::env::var_os("LARP_FG_BACKEND");
        // SAFETY: isolated single-var test, restored before returning.
        unsafe { std::env::set_var("LARP_FG_BACKEND", "streamline") };
        let shown = STARTS[fg_idx].values[current(&s, fg_idx)].0;
        let is_fixed = fixed(fg_idx);
        match prev {
            Some(v) => unsafe { std::env::set_var("LARP_FG_BACKEND", v) },
            None => unsafe { std::env::remove_var("LARP_FG_BACKEND") },
        }
        let _ = std::fs::remove_dir_all(&dir);

        assert!(is_fixed);
        assert_eq!(shown, "streamline");
    }
}
