// Sengled E13-N11 — Flood light with motion sensor light outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E13-N11").

device(#{
    zigbee_model: ["E13-N11"],
    model: "E13-N11",
    vendor: "Sengled",
    description: "Flood light with motion sensor light outdoor",
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false }),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1"] }),
    ],
});
