// Ekaza TS0225_EKAZA — 24 GHz presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ekaza.ts, "TS0225_EKAZA").

device(#{
    fingerprint: [
        #{ model_id: "TS0225", manufacturer_name: "_TZ3210_eep3fewj" },
        #{ model_id: "TS0225", manufacturer_name: "_TZ3210_ekjc2rzh" },
    ],
    model: "TS0225_EKAZA",
    vendor: "Ekaza",
    description: "24 GHz presence sensor",
    white_label: [
        #{ vendor: "Girier", model: "TS0225_GIRIER", description: "24 GHz ceiling presence sensor", fingerprint: [#{ manufacturer_name: "_TZ3210_ekjc2rzh" }] },
    ],

    exposes: [
        e::numeric("illuminance", access::STATE).with_description("Raw illuminance reported by the sensor"),
        e::numeric("presence_delay", access::STATE_SET).with_unit("s").with_description("Delay before reporting absence after presence is no longer detected").with_value_min(1).with_value_max(300).with_value_step(1),
    ],

    extend: [
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1"] }),
        numeric(#{ name: "detection_distance", cluster: "manuSpecificTuya2", attribute: #{ id: 57355, type: 33 }, description: "Maximum detection distance", unit: "m", value_min: 1, value_max: 6, value_step: 1, reporting: false }),
        tuya::base(),
        tuya::datapoints([
            [101, "presence_delay", "raw"],
            [104, "illuminance", "raw"],
        ], #{ send_command: "sendData" }),
    ],

    configure: [
        zcl::read("ssIasZone", ["zoneStatus"], #{ endpoint: 1 }),
    ],
});
