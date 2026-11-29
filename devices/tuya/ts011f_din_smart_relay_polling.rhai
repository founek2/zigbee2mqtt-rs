// Tuya TS011F_din_smart_relay_polling — Din smart relay (with power monitoring via polling)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_din_smart_relay_polling").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_qeuvnohg" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_6l1pjfqe" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_2iiimqs9" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_viqwamhn" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_ky0fq4ho" },
    ],
    model: "TS011F_din_smart_relay_polling",
    vendor: "Tuya",
    description: "Din smart relay (with power monitoring via polling)",
    white_label: [
        #{ vendor: "Tongou", model: "TO-Q-SY1-JZT", description: "Din smart relay (with power monitoring via polling)", fingerprint: [#{ manufacturer_name: "_TZ3000_qeuvnohg" }] },
        #{ vendor: "TOMZN", model: "TOB9Z-63M", description: "Din smart relay (with power monitoring via polling)", fingerprint: [#{ manufacturer_name: "_TZ3000_6l1pjfqe" }] },
        #{ vendor: "Nous", model: "DZ", description: "DIN Switch (with power monitoring via polling)", fingerprint: [#{ manufacturer_name: "_TZ3000_2iiimqs9" }] },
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
        tuya::electricity_measurement_poll(),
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
