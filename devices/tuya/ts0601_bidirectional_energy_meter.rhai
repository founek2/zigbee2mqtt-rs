// Tuya TS0601_bidirectional_energy meter — Bidirectional energy meter with 150A Current Clamp
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_bidirectional_energy meter").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ac0fhfiq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ac0fhfiq" },
    ],
    model: "TS0601_bidirectional_energy meter",
    vendor: "Tuya",
    description: "Bidirectional energy meter with 150A Current Clamp",

    exposes: [
        e::energy(),
        e::produced_energy(),
        e::power(),
        e::voltage(),
        e::current(),
        e::enum_("energy_flow", access::STATE, ["consuming", "producing"]).with_description("Direction of energy"),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "energy", "divideBy100"],
            [2, "produced_energy", "divideBy100"],
            [6, (), "phaseVariant3"],
            [102, "energy_flow", #{ lookup: #{ "consuming": 0, "producing": 1 } }],
        ]),
    ],
});
