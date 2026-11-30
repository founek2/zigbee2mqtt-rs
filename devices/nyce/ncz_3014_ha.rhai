// Nyce NCZ-3014-HA — Garage door tilt sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nyce.ts, "NCZ-3014-HA").

device(#{
    zigbee_model: ["3014"],
    model: "NCZ-3014-HA",
    vendor: "Nyce",
    description: "Garage door tilt sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
    ],
});
