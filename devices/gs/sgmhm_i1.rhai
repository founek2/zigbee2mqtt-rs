// GS SGMHM-I1 — Methane gas sensor
// Port of the zigbee-herdsman-converters definition (src/devices/gs.ts, "SGMHM-I1").

device(#{
    zigbee_model: ["SGMHM-I1"],
    model: "SGMHM-I1",
    vendor: "GS",
    description: "Methane gas sensor",

    extend: [
        ias_zone_alarm(#{ zone_type: "gas", zone_attributes: ["alarm_2"] }),
    ],
});
