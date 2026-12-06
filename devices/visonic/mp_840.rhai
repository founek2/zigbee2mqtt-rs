// Visonic MP-840 — Long range pet immune PIR motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/visonic.ts, "MP-840").

device(#{
    zigbee_model: ["MP-840"],
    model: "MP-840",
    vendor: "Visonic",
    description: "Long range pet immune PIR motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
        e::battery_voltage(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],
});
