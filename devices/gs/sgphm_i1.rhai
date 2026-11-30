// GS SGPHM-I1 — Propane gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SGPHM-I1").

device(#{
    zigbee_model: ["SGPHM-I1"],
    model: "SGPHM-I1",
    vendor: "GS",
    description: "Propane gas sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "gas", zone_attributes: ["alarm_2"] }),
    ],
});
