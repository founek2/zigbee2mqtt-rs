// Visonic MP-841 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/visonic.ts, "MP-841").

device(#{
    zigbee_model: ["MP-841"],
    model: "MP-841",
    vendor: "Visonic",
    description: "Motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
