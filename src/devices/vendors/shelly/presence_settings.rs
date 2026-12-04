//! `SHELLY_PRESENCE_SETTING_GROUPS`: the Presence Gen4 sensor settings, one composite expose and
//! one `Presence.SetConfig` per group. Each setting has its path in the RPC config.

use serde_json::{Map, Value as Json, json};

use super::presence::{GroupWrite, merge_config};
use crate::devices::exposes::{Expose, access};

/// `SHELLY_PRESENCE_SENSITIVITY_CUSTOM`: reported by the device, never written
const SENSITIVITY_CUSTOM: &str = "custom";

const WRITE_ONLY: &str = "Write-only: the device cannot report these back over Zigbee, so they show what was last set from here";

enum Kind {
    /// `num(name, min, max, step, label, description, unit)`
    Number {
        min: f64,
        max: f64,
        step: f64,
        unit: Option<&'static str>,
    },
    Enum(&'static [&'static str]),
    Binary,
}

pub(super) struct Setting {
    key: &'static str,
    path: &'static [&'static str],
    label: &'static str,
    description: &'static str,
    kind: Kind,
}

pub(super) struct Group {
    pub(super) key: &'static str,
    label: &'static str,
    description: &'static str,
    settings: &'static [Setting],
}

impl Setting {
    fn expose(&self) -> Expose {
        let e = match self.kind {
            Kind::Number {
                min,
                max,
                step,
                unit,
            } => {
                let e = Expose::numeric(self.key, access::STATE_SET)
                    .with_value_min(crate::devices::number_json(min))
                    .with_value_max(crate::devices::number_json(max))
                    .with_value_step(crate::devices::number_json(step))
                    .with_label(self.label)
                    .with_description(self.description);
                return match unit {
                    Some(u) => e.with_unit(u),
                    None => e,
                };
            }
            Kind::Enum(values) => Expose::enumeration(
                self.key,
                access::STATE_SET,
                values.iter().map(|v| json!(v)).collect(),
            ),
            Kind::Binary => Expose::binary(self.key, access::STATE_SET, json!(true), json!(false)),
        };
        e.with_label(self.label).with_description(self.description)
    }
}

impl Group {
    pub(super) fn expose(&self) -> Expose {
        let composite = Expose::composite(self.key, self.key, access::STATE_SET)
            .with_label(self.label)
            .with_description(&format!("{}. {WRITE_ONLY}", self.description));
        self.settings
            .iter()
            .fold(composite, |c, s| c.with_feature(s.expose()))
            .with_category("config")
    }

    /// The RPC config and the state of the settings given in `value`; the others are left out.
    pub(super) fn config(&self, value: &Map<String, Json>) -> GroupWrite {
        let (mut config, mut state) = (Map::new(), Map::new());
        for s in self.settings {
            let Some(given) = value.get(s.key) else {
                continue;
            };
            if s.key == "sensitivity" && given == SENSITIVITY_CUSTOM {
                anyhow::bail!(
                    "Sensitivity 'custom' is reported by the device, not set: adjust the individual detection thresholds instead"
                );
            }
            merge_config(&mut config, s.path, given.clone());
            state.insert(s.key.into(), given.clone());
        }
        Ok((config, state))
    }
}

const fn num(
    key: &'static str,
    path: &'static [&'static str],
    (min, max, step): (f64, f64, f64),
    label: &'static str,
    description: &'static str,
    unit: Option<&'static str>,
) -> Setting {
    Setting {
        key,
        path,
        label,
        description,
        kind: Kind::Number {
            min,
            max,
            step,
            unit,
        },
    }
}

const METRES: Option<&str> = Some("m");
const PERCENT: Option<&str> = Some("%");

pub(super) const GROUPS: &[Group] = &[
    Group {
        key: "mounting",
        label: "Mounting",
        description: "How and where the sensor is mounted",
        settings: &[
            num(
                "installation_height",
                &["sensor", "height"],
                (0.0, 5.0, 0.1),
                "Installation height",
                "Height the sensor is mounted at",
                METRES,
            ),
            Setting {
                key: "sensor_position",
                path: &["sensor", "position"],
                label: "Sensor position",
                description: "Where the sensor is mounted on the wall",
                kind: Kind::Enum(&["center", "left", "right"]),
            },
            Setting {
                key: "sensor_flipped",
                path: &["sensor", "flipped"],
                label: "Sensor flipped",
                description: "Sensor is mounted rotated by 180 degrees",
                kind: Kind::Binary,
            },
        ],
    },
    Group {
        key: "detection",
        label: "Detection",
        description: "How the radar decides that someone is there",
        settings: &[
            Setting {
                key: "sensitivity",
                path: &["sensor", "sensitivity"],
                label: "Sensitivity",
                description: "Detection responsiveness. Reported as 'custom' while the fine-tuning values differ from a preset",
                kind: Kind::Enum(&["low", "medium", "high", SENSITIVITY_CUSTOM]),
            },
            Setting {
                key: "radar_power",
                path: &["sensor", "power"],
                label: "Radar power",
                description: "Transmit power of the radar sensor",
                kind: Kind::Enum(&["low", "medium", "high"]),
            },
            num(
                "minimum_range",
                &["zmin"],
                (0.0, 5.0, 0.1),
                "Minimum range",
                "Lower detection limit",
                METRES,
            ),
            num(
                "maximum_range",
                &["zmax"],
                (0.0, 5.0, 0.1),
                "Maximum range",
                "Upper detection limit",
                METRES,
            ),
            num(
                "tracked_objects",
                &["num_tracks"],
                (1.0, 10.0, 1.0),
                "Tracked objects",
                "How many objects the sensor tracks at once",
                None,
            ),
        ],
    },
    Group {
        key: "leds",
        label: "LEDs",
        description: "Brightness of the status LEDs and their night mode",
        settings: &[
            num(
                "brightness",
                &["leds", "brightness"],
                (0.0, 100.0, 1.0),
                "Brightness",
                "Brightness of the status LEDs, 0 turns them off",
                PERCENT,
            ),
            Setting {
                key: "night_mode",
                path: &["leds", "night_mode", "enable"],
                label: "Night mode",
                description: "Limit the LED brightness during the configured night hours",
                kind: Kind::Binary,
            },
            num(
                "night_mode_brightness",
                &["leds", "night_mode", "brightness"],
                (0.0, 100.0, 1.0),
                "Night mode brightness",
                "Brightness limit while night mode is active",
                PERCENT,
            ),
        ],
    },
    Group {
        key: "tuning",
        label: "Fine-tuning",
        description: "Detection internals. Changing any of these makes the device report its sensitivity as 'custom'",
        settings: &[
            num(
                "detection_points",
                &["sensor", "points"],
                (10.0, 100.0, 1.0),
                "Detection points",
                "Object recognition threshold",
                None,
            ),
            num(
                "velocity_threshold",
                &["sensor", "velocity"],
                (0.0, 1.0, 0.01),
                "Velocity threshold",
                "Velocity threshold",
                None,
            ),
            num(
                "snr_threshold",
                &["sensor", "snr"],
                (10.0, 100.0, 1.0),
                "SNR threshold",
                "Signal-to-noise threshold",
                None,
            ),
            num(
                "maximum_velocity_difference",
                &["sensor", "max_velocity"],
                (1.0, 50.0, 1.0),
                "Maximum velocity difference",
                "Largest velocity difference still treated as one object",
                None,
            ),
            num(
                "motion_activation_threshold",
                &["sensor", "state", "det_act_thr"],
                (1.0, 100.0, 1.0),
                "Motion activation threshold",
                "How readily a detected object counts as active",
                None,
            ),
            num(
                "motion_release_threshold",
                &["sensor", "state", "det_free_thr"],
                (1.0, 100.0, 1.0),
                "Motion release threshold",
                "How readily a detected object is released again",
                None,
            ),
            num(
                "tracking_loss_threshold",
                &["sensor", "state", "act_free_thr"],
                (1.0, 1000.0, 1.0),
                "Tracking loss threshold",
                "How long an active object may be lost before it is released",
                None,
            ),
            num(
                "stillness_tracking_threshold",
                &["sensor", "state", "stat_free_thr"],
                (1.0, 1000.0, 1.0),
                "Stillness tracking threshold",
                "How long a motionless object stays tracked",
                None,
            ),
            num(
                "stillness_timeout_threshold",
                &["sensor", "state", "sleep_free_thr"],
                (1.0, 65535.0, 1.0),
                "Stillness timeout threshold",
                "How long a sleeping object stays tracked before it is released",
                None,
            ),
        ],
    },
];
