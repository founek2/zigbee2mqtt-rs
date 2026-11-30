// OWON WLS316 — Water leak sensor
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "WLS316").

device(#{
    zigbee_model: ["WLS316"],
    model: "WLS316",
    vendor: "OWON",
    description: "Water leak sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
        force_power_source("Battery"),
    ],
});
