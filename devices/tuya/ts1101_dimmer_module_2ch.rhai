// Tuya TS1101_dimmer_module_2ch — Zigbee dimmer module 2 channel
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS1101_dimmer_module_2ch").

device(#{
    fingerprint: [
        #{ model_id: "TS1101", manufacturer_name: "_TZ3000_7ysdnebc" },
    ],
    model: "TS1101_dimmer_module_2ch",
    vendor: "Tuya",
    description: "Zigbee dimmer module 2 channel",
    white_label: [
        #{ vendor: "OXT", model: "SWTZ25" },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        tuya::light(#{ min_brightness: "attribute", endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
