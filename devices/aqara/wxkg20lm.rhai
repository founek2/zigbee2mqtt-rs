// Aqara WXKG20LM — Wireless mini switch E1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.remote.acn007").

device(#{
    zigbee_model: ["lumi.remote.acn007"],
    model: "WXKG20LM",
    vendor: "Aqara",
    description: "Wireless mini switch E1",

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["single", "double", "hold", "release"]),
        e::device_temperature(),
        e::power_outage_count(),
    ],

    from_zigbee: [fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::action_multistate(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],

    extend: [quirk_checkin_interval("1_HOUR")],
});
