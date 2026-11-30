// Namron 4512770 — Zigbee multisensor (white)
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512770").

device(#{
    zigbee_model: ["4512770", "4512771"],
    model: "4512770",
    vendor: "Namron",
    description: "Zigbee multisensor (white)",
    white_label: [
        #{ vendor: "Namron", model: "4512771", description: "Zigbee multisensor (black)", fingerprint: [#{ model_id: "4512771" }] },
    ],

    exposes: [
        e::occupancy(),
        e::battery(),
        e::battery_voltage(),
        e::temperature(),
        e::humidity(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), fz::temperature(), fz::humidity()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 3 }),
        zcl::bind("msRelativeHumidity", #{ endpoint: 4 }),
    ],
});
