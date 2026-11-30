// Tuya THS317-ET-TY — Temperature sensor with probe
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "THS317-ET-TY").

device(#{
    fingerprint: [
        #{ model_id: "TS0201", manufacturer_name: "_TZE200_iq4ygaai" },
        #{ model_id: "TS0201", manufacturer_name: "_TZE200_01fvxamo" },
    ],
    model: "THS317-ET-TY",
    vendor: "Tuya",
    description: "Temperature sensor with probe",
    white_label: [
        #{ vendor: "OWON", model: "THS317-ET-EY", description: "Temperature sensor with probe", fingerprint: [#{ manufacturer_name: "_TZE200_01fvxamo" }] },
    ],

    exposes: [
        e::temperature(),
        e::battery(),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [4, "battery", "raw"],
        ]),
    ],
});
