// Tuya TS0052_2 — Zigbee dimmer module 2 channel
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0052_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0052", manufacturer_name: "_TZ3000_zjtxnoft" },
        #{ model_id: "TS0052", manufacturer_name: "_TZ3000_kvwrdf47" },
        #{ model_id: "TS0052", manufacturer_name: "_TZ3000_sfibawtr" },
    ],
    model: "TS0052_2",
    vendor: "Tuya",
    description: "Zigbee dimmer module 2 channel",

    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        tuya::light(#{ power_on_behavior: true, configure_reporting: true, switch_type: true, min_brightness: "attribute", endpoint_names: ["l1", "l2"] }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
