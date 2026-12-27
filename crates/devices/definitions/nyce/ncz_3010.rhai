// Nyce NCZ-3010 — Door hinge sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nyce.ts, "NCZ-3010").

device(#{
    zigbee_model: ["3010"],
    model: "NCZ-3010",
    vendor: "Nyce",
    description: "Door hinge sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
