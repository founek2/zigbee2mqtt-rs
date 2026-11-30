// Immax 07743L — Neo Smart LED E27 11W RGB + CCT, color, dimmable, Zigbee 3.0
// Port of the zigbee-herdsman-converters definition (src/devices/immax.ts, "07743L").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_pwauw3g2" },
    ],
    model: "07743L",
    vendor: "Immax",
    description: "Neo Smart LED E27 11W RGB + CCT, color, dimmable, Zigbee 3.0",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],
});
