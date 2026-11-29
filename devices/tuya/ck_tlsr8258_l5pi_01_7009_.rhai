// eWeLink CK-TLSR8258-L5PI-01(7009) — Zigbee 3.0 18W led light bulb E27 RGBCW
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "CK-TLSR8258-L5PI-01(7009)").

device(#{
    zigbee_model: ["CK-TLSR8258-L5PI-01(7009)"],
    model: "CK-TLSR8258-L5PI-01(7009)",
    vendor: "eWeLink",
    description: "Zigbee 3.0 18W led light bulb E27 RGBCW",

    extend: [
        light(#{ color_temp: #{ range: [153, 370] }, effect: true, power_on_behavior: true, color: #{ modes: ["xy", "hs"] } }),
    ],
});
