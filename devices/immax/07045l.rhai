// Immax 07045L — Magnetic contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07045L").

device(#{
    zigbee_model: ["DoorWindow-Sensor-ZB3.0"],
    model: "07045L",
    vendor: "Immax",
    description: "Magnetic contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1()],
});
