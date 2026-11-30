// ORVIBO DS20Z07B — Downlight (S series)
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "DS20Z07B").

device(#{
    zigbee_model: ["4a33f5ea766a4c96a962b371ffde9943"],
    model: "DS20Z07B",
    vendor: "ORVIBO",
    description: "Downlight (S series)",

    extend: [
        light(#{ color_temp: #{ range: [166, 370] } }),
    ],
});
