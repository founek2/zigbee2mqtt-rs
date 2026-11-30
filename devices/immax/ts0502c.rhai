// Immax TS0502C — Neo FINO Smart pendant light black 80cm CCT 60W, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "TS0502C").

device(#{
    fingerprint: [
        #{ model_id: "TS0502C", manufacturer_name: "_TZ3210_6pwpez2j" },
    ],
    model: "TS0502C",
    vendor: "Immax",
    description: "Neo FINO Smart pendant light black 80cm CCT 60W, Zigbee 3.0",

    extend: [
        light(#{ color_temp: #{ range: [153, 500] } }),
    ],
});
