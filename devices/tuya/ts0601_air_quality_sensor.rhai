// Tuya TS0601_air_quality_sensor — Air quality sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_air_quality_sensor").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_8ygsuhe1" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yvx5lh6k" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_ryfmq5rl" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_c2fmom5z" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_mja3fuja" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_c2fmom5z" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_yvx5lh6k" },
    ],
    model: "TS0601_air_quality_sensor",
    vendor: "Tuya",
    description: "Air quality sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::co2(),
        e::numeric("voc", access::STATE).with_label("VOC").with_unit("ppb").with_description("Measured VOC value"),
        e::numeric("formaldehyd", access::STATE).with_unit("µg/m³").with_description("The measured formaldehyd value"),
    ],

    from_zigbee: [tuya::fz_air_quality()],
});
