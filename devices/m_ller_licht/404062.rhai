// Müller Licht 404062 — Kea RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/muller_licht.ts, "404062").

device(#{
    fingerprint: [
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_mntza0sw" },
        #{ model_id: "TS0505B", manufacturer_name: "_TZ3210_r0vzq1oj" },
    ],
    model: "404062",
    vendor: "Müller Licht",
    description: "Kea RGB+CCT",
    to_zigbee: [#{ key: ["tint_scene"],
           // manufacturer MUELLER_LICHT_INTERNATIONAL_INC
           convert_set: |key, value, meta| [zcl::write("genBasic", 16389, "uint8", value, #{ manufacturer_code: 4635 })] }],

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, color: true }),
    ],
});
