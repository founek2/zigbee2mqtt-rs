// Brimate FZB8708HD-S1 — Smart motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/brimate.ts, "FZB8708HD-S1").

device(#{
    zigbee_model: ["FB56-BOT02HM1A5"],
    model: "FZB8708HD-S1",
    vendor: "Brimate",
    description: "Smart motion sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1()],
});
