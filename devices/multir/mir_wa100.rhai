// MultIR MIR-WA100 — Water leakage sensor
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-WA100").

device(#{
    zigbee_model: ["MIR-WA100"],
    model: "MIR-WA100",
    vendor: "MultIR",
    description: "Water leakage sensor",

    extend: [
        battery(),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
