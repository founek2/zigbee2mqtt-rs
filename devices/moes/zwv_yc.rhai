// Moes ZWV-YC — Water valve
// Port of the zigbee-herdsman-converters definition (src/devices/moes.ts, "ZWV-YC").

device(#{
    fingerprint: [
        #{ model_id: "TS0049", manufacturer_name: "_TZ3000_cjfmu5he" },
        #{ model_id: "TS0049", manufacturer_name: "_TZ3000_mq4wujmp" },
        #{ model_id: "TS0049", manufacturer_name: "_TZ3000_5af5r192" },
        #{ model_id: "TS0049", manufacturer_name: "_TZ3000_ogjpfoyn" },
    ],
    model: "ZWV-YC",
    vendor: "Moes",
    description: "Water valve",

    extend: [
        battery(),
        on_off(#{ power_on_behavior: false, configure_reporting: true }),
    ],
});
