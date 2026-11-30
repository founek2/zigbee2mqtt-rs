// Paulmann 501.39 — Universal-switch white
// Port of the zigbee-herdsman-converters definition (src/devices/paulmann.ts, "501.39").

device(#{
    fingerprint: [
        #{ model_id: "TS000F", manufacturer_name: "_TZ3210_hjxqqofs\u0000" },
    ],
    model: "501.39",
    vendor: "Paulmann",
    description: "Universal-switch white",

    extend: [
        on_off(#{ power_on_behavior: false }),
    ],
});
