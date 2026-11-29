// Tuya TS0503B_hs — RGB COB LED Strip
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0503B_hs").

device(#{
    fingerprint: [
        #{ model_id: "TS0503B", manufacturer_name: "_TZ3210_rbixajyp" },
        #{ model_id: "TS0503B", manufacturer_name: "_TZ3210_w7ge4ldo" },
    ],
    model: "TS0503B_hs",
    vendor: "Tuya",
    description: "RGB COB LED Strip",

    extend: [
        tuya::light(#{ color: #{ modes: ["hs"] } }),
    ],
});
