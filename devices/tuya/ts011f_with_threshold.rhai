// Tuya TS011F_with_threshold — Din rail switch with power monitoring and threshold settings
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_with_threshold").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_cayepv1a" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_lepzuhto" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_qystbcjg" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_zrm3oxsh" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_303avxxt" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_ibefeicf" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_zjchz7pd" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_zv6x8bt2" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_yi0n4xfd" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_3o7r0mno" },
    ],
    model: "TS011F_with_threshold",
    vendor: "Tuya",
    description: "Din rail switch with power monitoring and threshold settings",
    white_label: [
        #{ vendor: "Tongou", model: "TO-Q-SY2-163JZT", description: "Smart circuit breaker", fingerprint: [#{ manufacturer_name: "_TZ3000_cayepv1a" }, #{ manufacturer_name: "_TZ3000_yi0n4xfd" }] },
        #{ vendor: "EARU", model: "EAKCB-T-M-Z", description: "Smart circuit breaker", fingerprint: [#{ manufacturer_name: "_TZ3000_lepzuhto" }] },
        #{ vendor: "EARU", model: "EAYCB-Z-2P", description: "Smart circuit breaker with leakage protection", fingerprint: [#{ manufacturer_name: "_TZ3000_zrm3oxsh" }] },
        #{ vendor: "UNSH", model: "SMKG-1KNL-EU-Z", description: "Smart circuit Breaker", fingerprint: [#{ manufacturer_name: "_TZ3000_qystbcjg" }] },
        #{ vendor: "Tomzn", model: "TOB9Z-VAP", description: "Smart circuit breaker", fingerprint: [#{ manufacturer_name: "_TZ3000_303avxxt" }, #{ manufacturer_name: "_TZ3000_ibefeicf" }] },
        #{ vendor: "Immax", model: "07573L", description: "Smart circuit breaker", fingerprint: [#{ manufacturer_name: "_TZ3000_zjchz7pd" }] },
        #{ vendor: "Moes", model: "A5", description: "Smart circuit breaker", fingerprint: [#{ manufacturer_name: "_TZ3000_zv6x8bt2" }] },
        #{ vendor: "Nova Digital", model: "MS-63A", description: "Smart circuit breaker", fingerprint: [#{ manufacturer_name: "_TZ3000_3o7r0mno" }] },
    ],
    ota: true,

    exposes: |device, options| {
        let exposes = [
        ];
        if is_dummy_device(device) || device.manufacturer_name in ["_TZ3000_3o7r0mno", "_TZ3000_cayepv1a", "_TZ3000_lepzuhto", "_TZ3000_qystbcjg", "_TZ3000_yi0n4xfd", "_TZ3000_zrm3oxsh", "_TZ3000_zv6x8bt2"] {
            exposes += [
                e::temperature(),
                e::numeric("temperature_threshold", access::STATE_SET).with_unit("°C").with_description("High temperature threshold").with_value_min(40).with_value_max(100).with_value_step(1),
                e::binary("temperature_breaker", access::STATE_SET, "ON", "OFF").with_description("High temperature breaker"),
            ];
        }
        exposes += [
            e::numeric("power_threshold", access::STATE_SET).with_unit("kW").with_description("High power threshold").with_value_min(1).with_value_max(26).with_value_step(1),
            e::binary("power_breaker", access::STATE_SET, "ON", "OFF").with_description("High power breaker"),
            e::numeric("over_current_threshold", access::STATE_SET).with_unit("A").with_description("Over-current threshold").with_value_min(1).with_value_max(65).with_value_step(1),
            e::binary("over_current_breaker", access::STATE_SET, "ON", "OFF").with_description("Over-current breaker"),
            e::numeric("over_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Over-voltage threshold").with_value_min(90).with_value_max(265).with_value_step(1),
            e::binary("over_voltage_breaker", access::STATE_SET, "ON", "OFF").with_description("Over-voltage breaker"),
            e::numeric("under_voltage_threshold", access::STATE_SET).with_unit("V").with_description("Under-voltage threshold").with_value_min(75).with_value_max(240).with_value_step(1),
            e::binary("under_voltage_breaker", access::STATE_SET, "ON", "OFF").with_description("Under-voltage breaker"),
        ];
        exposes
    },

    from_zigbee: [fz::temperature(), local::fz_ts011f_thresholds()],
    to_zigbee: [local::tz_ts011f_thresholds()],

    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: "ts011f", power_outage_memory: true, indicator_mode: true, on_off_countdown: true, child_lock: true }),
        identify(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::command("genBasic", "tuyaSetup", #{  }, #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        zcl::bind("seMetering", #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50, #{ endpoint: 1 }),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10, #{ endpoint: 1 }),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257, #{ endpoint: 1 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
