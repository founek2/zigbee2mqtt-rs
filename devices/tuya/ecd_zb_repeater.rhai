// ECODO ECD-ZB-REPEATER — Zigbee repeater
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ECD-ZB-REPEATER").

device(#{
    fingerprint: [
        #{ model_id: "TS0501B", manufacturer_name: "_TZ3210_cmnwaylf" },
    ],
    model: "ECD-ZB-REPEATER",
    vendor: "ECODO",
    description: "Zigbee repeater",

    extend: [
        tuya::light(#{ homeassistant: #{ entityCategory: "config", icon: "mdi:led-on", name: "Indicator LED" } }),
    ],
});
