// Tuya TS0601_smart_air_house_keeper — Smart air house keeper
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_smart_air_house_keeper").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_dwcarsat" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_dwcarsat" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_blfcpsxz" },
    ],
    model: "TS0601_smart_air_house_keeper",
    vendor: "Tuya",
    description: "Smart air house keeper",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::co2(),
        e::numeric("voc", access::STATE).with_label("VOC").with_unit("ppb").with_description("Measured VOC value"),
        e::numeric("formaldehyd", access::STATE).with_unit("µg/m³").with_description("The measured formaldehyd value"),
        e::numeric("pm25", access::STATE).with_label("PM25").with_unit("µg/m³").with_description("Measured PM2.5 (particulate matter) concentration").with_value_min(0).with_value_max(999).with_value_step(1),
    ],

    from_zigbee: [tuya::fz_air_quality()],
});
