// KURVIA ZB-CL01 — GU10 GRBWC built from AliExpress
// Port of the zigbee-herdsman-converters definition (src/devices/kurvia.ts, "ZB-CL01").

device(#{
    zigbee_model: ["ZB-CL01"],
    model: "ZB-CL01",
    vendor: "KURVIA",
    description: "GU10 GRBWC built from AliExpress",
    to_zigbee: [tz::on_off()],

    extend: [
        light(#{ color_temp: #{ range: [250, 454] }, color: #{ apply_red_fix: true, enhanced_hue: false } }),
    ],
});
