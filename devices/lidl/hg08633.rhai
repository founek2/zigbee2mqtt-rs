// Lidl HG08633 — Livarno gardenspot RGB
// Port of the zigbee-herdsman-converters definition (src/devices/lidl.ts, "HG08633").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3000_lxw3zcdk" },
    ],
    model: "HG08633",
    vendor: "Lidl",
    description: "Livarno gardenspot RGB",

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: #{ modes: ["hs", "xy"] } }),
    ],
});
