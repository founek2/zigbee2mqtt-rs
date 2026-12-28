//! `tuya.modernExtend.tuyaOnOff`: Tuya switches and plugs (power on behavior, indicator and
//! backlight modes, child lock, switch types, countdown, inching, electrical measurements).

use std::sync::Arc;

mod converters;
mod extra;

/// `tuya.tz.backlight_indicator_mode_1`
pub use converters::tz_backlight_indicator_mode as tz_backlight_indicator_mode_1;
pub use converters::{
    fz_backlight_mode_low_medium_high, fz_indicator_mode, fz_power_on_behavior_1,
    fz_power_on_behavior_2, fz_power_outage_memory, fz_relay_din_led_indicator, fz_switch_type,
    tz_backlight_indicator_mode_2, tz_power_on_behavior_1, tz_power_on_behavior_2,
    tz_relay_din_led_indicator, tz_switch_type,
};
use converters::{
    fz_child_lock, fz_countdown, tz_backlight_indicator_mode, tz_child_lock, tz_on_off_countdown,
};
pub(super) use converters::{fz_lookup, tz_lookup};

use super::metering::fz_ts011f_electrical_measurement;
use super::{exposes, inching};
use crate::converters::{fz_electrical_measurement, fz_metering, fz_on_off, tz_on_off};
use crate::exposes::{Expose, access, presets};
use crate::extends::set_power_source_when_unknown;
use crate::{Extend, FromZigbee, ToZigbee};
use model::database::DeviceRecord;

/// A `tuyaOnOff` feature: off, on, or for some manufacturers only (herdsman's
/// `(manufacturerName) => ...` predicates; the converters are always registered, the predicate
/// decides the exposes).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Feature {
    #[default]
    Off,
    On,
    /// `(m) => [..].includes(m)` / `m === ".."`
    If(Vec<String>),
    /// `(m) => ![..].includes(m)` / `m !== ".."`
    Unless(Vec<String>),
}

impl Feature {
    fn enabled(&self) -> bool {
        *self != Self::Off
    }

    /// Whether the exposes are shown for `device` (herdsman's dummy device has no manufacturer).
    fn shown(&self, device: Option<&DeviceRecord>) -> bool {
        let listed = |names: &[String]| {
            device
                .and_then(|d| d.manuf_name.as_deref())
                .is_some_and(|m| names.iter().any(|n| n == m))
        };
        match self {
            Self::Off => false,
            Self::On => true,
            Self::If(names) => listed(names),
            Self::Unless(names) => !listed(names),
        }
    }
}

/// `electricalMeasurements` with the default or the TS011F converter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElectricalMeasurements {
    /// `fz.electrical_measurement`
    Standard,
    /// `tuya.fz.TS011F_electrical_measurement` (zero values delayed)
    Ts011f,
}

/// The arguments of `tuyaOnOff`.
#[derive(Clone, Debug)]
pub struct OnOffOptions {
    pub endpoints: Option<Vec<String>>,
    pub on_off_countdown: Feature,
    pub power_outage_memory: Feature,
    pub power_on_behavior2: Feature,
    /// default `true`
    pub power_on_behavior: bool,
    pub switch_type: Feature,
    pub switch_type_button: Feature,
    pub backlight_mode_off_on: Feature,
    pub backlight_mode_off_normal_inverted: bool,
    pub indicator_mode: Feature,
    pub electrical_measurements: Option<ElectricalMeasurements>,
    pub child_lock: Feature,
    pub inching_switch: Feature,
    pub power_on_behavior3: bool,
    pub switch_type_curtain: bool,
    pub backlight_mode_low_medium_high: bool,
    pub indicator_mode_none_relay_pos: bool,
    pub switch_mode: bool,
}

impl Default for OnOffOptions {
    fn default() -> Self {
        Self {
            endpoints: None,
            on_off_countdown: Feature::Off,
            power_outage_memory: Feature::Off,
            power_on_behavior2: Feature::Off,
            power_on_behavior: true,
            switch_type: Feature::Off,
            switch_type_button: Feature::Off,
            backlight_mode_off_on: Feature::Off,
            backlight_mode_off_normal_inverted: false,
            indicator_mode: Feature::Off,
            electrical_measurements: None,
            child_lock: Feature::Off,
            inching_switch: Feature::Off,
            power_on_behavior3: false,
            switch_type_curtain: false,
            backlight_mode_low_medium_high: false,
            indicator_mode_none_relay_pos: false,
            switch_mode: false,
        }
    }
}

/// The parts the features add, in herdsman's order.
#[derive(Default)]
struct Parts {
    exposes: Vec<(Feature, Vec<Expose>)>,
    from_zigbee: Vec<FromZigbee>,
    to_zigbee: Vec<ToZigbee>,
    responders: Vec<crate::Responder>,
}

impl Parts {
    fn feature(
        &mut self,
        f: &Feature,
        exposes: Vec<Expose>,
        fz: Vec<FromZigbee>,
        tz: Vec<ToZigbee>,
    ) {
        if f.enabled() {
            self.exposes.push((f.clone(), exposes));
            self.from_zigbee.extend(fz);
            self.to_zigbee.extend(tz);
        }
    }
}

/// `tuya.modernExtend.tuyaOnOff(args)`
pub fn on_off(o: &OnOffOptions) -> Extend {
    let mut p = Parts::default();
    let per_endpoint = |e: Expose| match &o.endpoints {
        Some(eps) => eps.iter().map(|ep| e.clone().with_endpoint(ep)).collect(),
        None => vec![e],
    };
    p.exposes
        .push((Feature::On, per_endpoint(presets::switch())));
    p.from_zigbee.push(fz_on_off());
    countdown(o, &mut p);
    power_on_behavior(o, &mut p, &per_endpoint);
    settings(o, &mut p);
    electrical_measurements(o, &mut p);
    p.feature(
        &o.child_lock,
        vec![presets::child_lock()],
        vec![fz_child_lock()],
        vec![tz_child_lock()],
    );
    if o.switch_mode {
        extra::switch_mode(o, &mut p);
    }
    let quantity = o.endpoints.as_ref().map_or(1, Vec::len);
    p.feature(
        &o.inching_switch,
        vec![inching::expose(quantity)],
        vec![inching::from_zigbee()],
        vec![inching::to_zigbee()],
    );
    let exposes = p.exposes;
    Extend {
        dynamic_exposes: vec![Arc::new(move |device, _| {
            exposes
                .iter()
                .filter(|(f, _)| f.shown(device))
                .flat_map(|(_, e)| e.clone())
                .collect()
        })],
        from_zigbee: p.from_zigbee,
        to_zigbee: p.to_zigbee,
        responders: p.responders,
        configure: vec![set_power_source_when_unknown("Mains (single phase)")],
        ..Default::default()
    }
}

/// `tuya.modernExtend.tuyaLedIndicator()` (`tuyaOnOff({backlightModeOffNormalInverted})`):
/// the backlight off / normal / inverted in `tuyaBacklightMode`.
pub fn led_indicator() -> Extend {
    Extend {
        exposes: vec![exposes::backlight_mode_off_normal_inverted()],
        from_zigbee: vec![fz_lookup(
            "genOnOff",
            "tuyaBacklightMode",
            "backlight_mode",
            &[(0, "off"), (1, "normal"), (2, "inverted")],
            false,
        )],
        to_zigbee: vec![tz_backlight_indicator_mode()],
        ..Default::default()
    }
}

/// `switchType`, `switchTypeButton`, the backlight modes and `indicatorMode`.
fn settings(o: &OnOffOptions, p: &mut Parts) {
    p.feature(
        &o.switch_type,
        vec![exposes::switch_type()],
        vec![fz_lookup(
            "manuSpecificTuya3",
            "switchType",
            "switch_type",
            &[(0, "toggle"), (1, "state"), (2, "momentary")],
            false,
        )],
        vec![tz_lookup(
            "switch_type",
            "manuSpecificTuya3",
            "switchType",
            &[("toggle", 0), ("state", 1), ("momentary", 2)],
        )],
    );
    if o.switch_type_curtain {
        extra::switch_type_curtain(p);
    }
    p.feature(
        &o.switch_type_button,
        vec![exposes::switch_type_button()],
        vec![fz_lookup(
            "manuSpecificTuya3",
            "switchType",
            "switch_type_button",
            &[(0, "release"), (1, "press")],
            false,
        )],
        vec![tz_lookup(
            "switch_type_button",
            "manuSpecificTuya3",
            "switchType",
            &[("release", 0), ("press", 1)],
        )],
    );
    p.feature(
        &o.backlight_mode_off_on,
        vec![exposes::backlight_mode_off_on()],
        vec![fz_lookup(
            "genOnOff",
            "tuyaBacklightSwitch",
            "backlight_mode",
            &[(0, "OFF"), (1, "ON")],
            false,
        )],
        vec![tz_lookup(
            "backlight_mode",
            "genOnOff",
            "tuyaBacklightSwitch",
            &[("off", 0), ("on", 1)],
        )],
    );
    if o.backlight_mode_low_medium_high {
        extra::backlight_low_medium_high(p);
    }
    if o.backlight_mode_off_normal_inverted {
        extra::add(p, led_indicator());
    }
    p.feature(
        &o.indicator_mode,
        vec![exposes::indicator_mode()],
        vec![fz_lookup(
            "genOnOff",
            "tuyaBacklightMode",
            "indicator_mode",
            &[(0, "off"), (1, "off/on"), (2, "on/off"), (3, "on")],
            false,
        )],
        vec![tz_backlight_indicator_mode()],
    );
    if o.indicator_mode_none_relay_pos {
        extra::indicator_none_relay_pos(p);
    }
}

/// `onOffCountdown`: `onTime` / `offWaitTime` reports and `onWithTimedOff`; without it `tz.on_off`.
fn countdown(o: &OnOffOptions, p: &mut Parts) {
    if !o.on_off_countdown.enabled() {
        p.to_zigbee.push(tz_on_off());
        return;
    }
    p.from_zigbee.push(fz_countdown("onTime"));
    // some devices (e.g. Lidl HG06620) report offWaitTime for ON + countdown
    p.from_zigbee.push(fz_countdown("offWaitTime"));
    p.to_zigbee.push(tz_on_off_countdown());
    let exposes = match (&o.on_off_countdown, &o.endpoints) {
        (Feature::If(_) | Feature::Unless(_), _) => vec![exposes::countdown()],
        (_, Some(eps)) => eps
            .iter()
            .map(|ep| {
                exposes::countdown()
                    .with_access(access::ALL)
                    .with_endpoint(ep)
            })
            .collect(),
        (_, None) => vec![exposes::countdown().with_access(access::ALL)],
    };
    p.exposes.push((o.on_off_countdown.clone(), exposes));
}

/// `powerOnBehavior2` (manuSpecificTuya3) / `powerOutageMemory` (genOnOff, legacy) /
/// `powerOnBehavior` (genOnOff).
fn power_on_behavior(
    o: &OnOffOptions,
    p: &mut Parts,
    per_endpoint: &dyn Fn(Expose) -> Vec<Expose>,
) {
    const BEHAVIOR: &[(i64, &str)] = &[(0, "off"), (1, "on"), (2, "previous")];
    let behavior_expose = || presets::power_on_behavior(&["off", "previous", "on"]);
    if o.power_outage_memory.enabled() || o.power_on_behavior2.enabled() {
        // registered first: both handle `power_on_behavior`, the first match wins
        p.feature(
            &o.power_on_behavior2,
            per_endpoint(behavior_expose()),
            vec![fz_lookup(
                "manuSpecificTuya3",
                "powerOnBehavior",
                "power_on_behavior",
                BEHAVIOR,
                true,
            )],
            vec![tz_lookup(
                "power_on_behavior",
                "manuSpecificTuya3",
                "powerOnBehavior",
                &[("off", 0), ("on", 1), ("previous", 2)],
            )],
        );
        p.feature(
            &o.power_outage_memory,
            vec![exposes::power_outage_memory()],
            vec![fz_lookup(
                "genOnOff",
                "moesStartUpOnOff",
                "power_outage_memory",
                &[(0, "off"), (1, "on"), (2, "restore")],
                true,
            )],
            vec![tz_power_on_behavior_1()],
        );
    } else if o.power_on_behavior3 {
        extra::power_on_behavior3(o, p);
    } else if o.power_on_behavior {
        p.feature(
            &Feature::On,
            vec![behavior_expose()],
            vec![fz_lookup(
                "genOnOff",
                "moesStartUpOnOff",
                "power_on_behavior",
                BEHAVIOR,
                true,
            )],
            vec![tz_power_on_behavior_1()],
        );
    }
}

fn electrical_measurements(o: &OnOffOptions, p: &mut Parts) {
    let Some(kind) = o.electrical_measurements else {
        return;
    };
    match kind {
        ElectricalMeasurements::Standard => p.from_zigbee.push(fz_electrical_measurement()),
        ElectricalMeasurements::Ts011f => {
            let (fz, responder) = fz_ts011f_electrical_measurement();
            p.from_zigbee.push(fz);
            p.responders.push(responder);
        }
    }
    p.from_zigbee.push(fz_metering());
    p.exposes.push((
        Feature::On,
        vec![
            presets::power(),
            presets::current(),
            presets::voltage(),
            presets::energy(),
        ],
    ));
}
