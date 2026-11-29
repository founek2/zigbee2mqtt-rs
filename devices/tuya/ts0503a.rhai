// Tuya TS0503A — Led strip controller
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0503A").

device(#{
    fingerprint: [
        #{ model_id: "TS0503A", manufacturer_name: "_TZ3000_obacbukl" },
    ],
    model: "TS0503A",
    vendor: "Tuya",
    description: "Led strip controller",

    extend: [
        tuya::light(#{ color: true }),
    ],
});
