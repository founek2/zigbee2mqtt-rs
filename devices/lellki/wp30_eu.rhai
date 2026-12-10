// LELLKI WP30-EU — Power cord 4 sockets EU (with power monitoring)
// Port of the zigbee-herdsman-converters definition (src/devices/lellki.ts, "WP30-EU").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_c7nc9w3c" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3210_c7nc9w3c" },
    ],
    model: "WP30-EU",
    vendor: "LELLKI",
    description: "Power cord 4 sockets EU (with power monitoring)",
    endpoints: #{ l1: 1, l2: 2, l3: 3 },

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::switch_().with_endpoint("l3"),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage"),
    ],

    from_zigbee: [fz::on_off_force_multiendpoint(), fz::electrical_measurement(), fz::metering(), tuya::fz_power_outage_memory()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_1()],

    extend: [
        tuya::electricity_measurement_poll(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 3 }),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
    ],
});
