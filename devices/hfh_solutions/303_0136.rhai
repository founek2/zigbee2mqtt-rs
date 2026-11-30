// HFH Solutions 303-0136 — LED controller
// Port of the zigbee-herdsman-converters definition (src/devices/hfh.ts, "303-0136").

device(#{
    zigbee_model: ["On-Air Combi CTW,303-0136"],
    model: "303-0136",
    vendor: "HFH Solutions",
    description: "LED controller",

    extend: [
        light(#{ color_temp: #{ range: [155, 495] } }),
    ],
});
