// Aqara WXKG11LM — Wireless mini switch
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_switch.aq2").

device(#{
    zigbee_model: ["lumi.sensor_switch.aq2", "lumi.remote.b1acn01"],
    model: "WXKG11LM",
    vendor: "Aqara",
    description: "Wireless mini switch",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["single", "double", "triple", "quadruple", "hold", "release"]),
        e::device_temperature(),
        e::power_outage_count(),
    ],

    from_zigbee: [
        lumi::action_multistate(),
        lumi::fz_action(),
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
    ],

    extend: [
        lumi::action_multistate(),
        quirk_checkin_interval("1_HOUR"),
        identify(#{ is_sleepy: true }),
    ],
});
