// Feibit SZT211_AW-P1 — Curtain Motor
// Port of the zigbee-herdsman-converters definition (src/devices/feibit.ts, "SZT211_AW-P1").

device(#{
    zigbee_model: ["FEB56-ZT21AAK1.6"],
    model: "SZT211_AW-P1",
    vendor: "Feibit",
    description: "Curtain Motor",

    extend: [
        window_covering(#{ controls: ["lift", "tilt"] }),
    ],
});
