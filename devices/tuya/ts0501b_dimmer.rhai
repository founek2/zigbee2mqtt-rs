// Tuya TS0501B_dimmer — Zigbee dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0501B_dimmer").

device(#{
    fingerprint: [
        #{ model_id: "TS0501B", manufacturer_name: "_TZB210_rkgngb5o" },
    ],
    model: "TS0501B_dimmer",
    vendor: "Tuya",
    description: "Zigbee dimmer",
    white_label: [
        #{ vendor: "Tuya", model: "L1(ZW)", description: "Light dimmer 0-10V", fingerprint: [#{ manufacturer_name: "_TZB210_rkgngb5o" }] },
    ],

    extend: [
        tuya::light(#{ color_temp: #{ range: [153, 500] }, configure_reporting: true, effect: false }),
    ],
});
