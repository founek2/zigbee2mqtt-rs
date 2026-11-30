// Lonsonho QS-Zigbee-D02-TRIAC-LN — 1 gang smart dimmer switch module with neutral
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "QS-Zigbee-D02-TRIAC-LN").

device(#{
    fingerprint: [
        #{ model_id: "TS110F", manufacturer_name: "_TYZB01_qezuin6k" },
    ],
    model: "QS-Zigbee-D02-TRIAC-LN",
    vendor: "Lonsonho",
    description: "1 gang smart dimmer switch module with neutral",

    extend: [
        tuya::light(#{ min_brightness: "attribute" }),
    ],
});
