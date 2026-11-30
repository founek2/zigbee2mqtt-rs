//! `m.battery()`

use std::sync::Arc;

use serde_json::{Value as Json, json};

use crate::devices::REPORT;
use crate::devices::converters::{fz, num, read};
use crate::devices::exposes::{Expose, access};
use crate::devices::extends::{ReportingConfig, setup_reporting};
use crate::devices::{Action, Extend, GetImpl, Payload, ToZigbee, number_json};

#[derive(Clone, Debug)]
pub struct BatteryArgs {
    pub percentage: bool,
    pub voltage: bool,
    pub low_status: bool,
    pub percentage_reporting: bool,
    pub voltage_reporting: bool,
    pub dont_divide_percentage: bool,
    /// `None` (herdsman `false`): the attribute is only read at configure, no reporting
    pub percentage_reporting_config: Option<ReportingConfig>,
    pub voltage_reporting_config: Option<ReportingConfig>,
    /// `voltageToPercentage`: battery percentage from the reported voltage
    pub voltage_to_percentage: Option<crate::devices::converters::VoltageToPercentage>,
}

impl Default for BatteryArgs {
    fn default() -> Self {
        let cfg = ReportingConfig {
            min: 3600,
            max: 65000,
            change: 10.0,
        };
        Self {
            percentage: true,
            voltage: false,
            low_status: false,
            percentage_reporting: true,
            voltage_reporting: false,
            dont_divide_percentage: false,
            percentage_reporting_config: Some(cfg),
            voltage_reporting_config: Some(cfg),
            voltage_to_percentage: None,
        }
    }
}

/// `m.battery()`
pub fn battery(args: BatteryArgs) -> Extend {
    let mut exposes = vec![];
    if args.percentage {
        exposes.push(
            Expose::numeric("battery", access::STATE_GET)
                .with_unit("%")
                .with_description("Remaining battery in %")
                .with_value_min(json!(0))
                .with_value_max(json!(100))
                .with_category("diagnostic"),
        );
    }
    if args.voltage {
        exposes.push(
            Expose::numeric("voltage", access::STATE_GET)
                .with_unit("mV")
                .with_description("Reported battery voltage in millivolts")
                .with_category("diagnostic"),
        );
    }
    if args.low_status {
        exposes.push(
            Expose::binary("battery_low", access::STATE, json!(true), json!(false))
                .with_description("Empty battery indicator")
                .with_category("diagnostic"),
        );
    }
    let a = args.clone();
    let from_zigbee = vec![fz(
        "genPowerCfg",
        REPORT,
        vec![],
        Arc::new(move |msg, _| {
            let mut p = Payload::new();
            if let Some(v) = num(&msg.data, "batteryPercentageRemaining").filter(|v| *v < 255.0) {
                let pct = if a.dont_divide_percentage { v } else { v / 2.0 };
                p.insert(
                    "battery".into(),
                    number_json(crate::devices::precision_round(pct, 2)),
                );
            }
            if let Some(v) = num(&msg.data, "batteryVoltage").filter(|v| *v < 255.0) {
                // deprecated: mV, should be V
                let voltage = a.voltage.then_some(v * 100.0);
                if let Some(mv) = voltage {
                    p.insert("voltage".into(), number_json(mv));
                }
                if let Some(curve) = a.voltage_to_percentage {
                    // `batteryVoltageToPercentage(undefined, ..)` without the voltage expose
                    let pct = curve.percentage(voltage.unwrap_or(f64::NAN));
                    p.insert("battery".into(), json!(pct));
                }
            }
            if let Some(v) = msg.data.get("batteryAlarmState").and_then(Json::as_u64)
                && a.low_status
            {
                let low = v & 0x0f != 0 || v & (0x0f << 10) != 0 || v & (0x0f << 20) != 0;
                p.insert("battery_low".into(), json!(low));
            }
            Some(p)
        }),
    )];
    let to_zigbee = vec![ToZigbee {
        endpoints: None,
        keys: vec!["battery".into(), "voltage".into()],
        options: vec![],
        set: None,
        get: Some(GetImpl::Native(Arc::new(|_, _| {
            Ok(vec![
                read("genPowerCfg", &["batteryPercentageRemaining"]),
                read("genPowerCfg", &["batteryVoltage"]),
            ])
        }))),
    }];
    let mut configure = vec![];
    // herdsman `setupConfigureForReporting`: with `config: false` the (gettable) attribute is
    // only read
    for (enabled, attribute, cfg) in [
        (
            args.percentage_reporting,
            "batteryPercentageRemaining",
            args.percentage_reporting_config,
        ),
        (
            args.voltage_reporting,
            "batteryVoltage",
            args.voltage_reporting_config,
        ),
    ] {
        if !enabled {
            continue;
        }
        match cfg {
            Some(cfg) => configure.extend(setup_reporting("genPowerCfg", attribute, cfg, true)),
            None => configure.push(Action::Optional(Box::new(read(
                "genPowerCfg",
                &[attribute],
            )))),
        }
    }
    Extend {
        exposes,
        from_zigbee,
        to_zigbee,
        configure,
        ..Default::default()
    }
}
