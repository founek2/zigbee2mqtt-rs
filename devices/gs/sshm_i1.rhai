// GS SSHM-I1 — Smoke detector
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SSHM-I1").

device(#{
    zigbee_model: ["SSHM-I1"],
    model: "SSHM-I1",
    vendor: "GS",
    description: "Smoke detector",

    extend: [
        ias_zone_alarm(#{ zone_type: "smoke", zone_attributes: ["alarm_1", "tamper", "battery_low"] }),
        battery(),
    ],
});
