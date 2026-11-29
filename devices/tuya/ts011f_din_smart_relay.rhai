// Tuya TS011F_din_smart_relay — Din smart relay (with power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_din_smart_relay").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_8bxrzyxz" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_vbfp8eyv" },
    ],
    model: "TS011F_din_smart_relay",
    vendor: "Tuya",
    description: "Din smart relay (with power monitoring)",
    white_label: [
        #{ vendor: "MatSee Plus", model: "ATMS1602Z" },
    ],
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage"),
        e::enum_("indicator_mode", access::STATE_SET, ["off", "on_off", "off_on"]).with_description("Relay LED indicator mode"),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement(), fz::metering(), tuya::fz_power_outage_memory(), tuya::fz_relay_din_led_indicator()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_1(), tuya::tz_relay_din_led_indicator()],

    extend: [
        tuya::base(),
    ],

    configure: [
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
