// Girier JR-ZDS01 — 1 gang mini switch
// Port of the zigbee-herdsman-converters definition (src/devices/girier.ts, "JR-ZDS01").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_majwnphg" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_6axxqqi2" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_zw7yf6yk" },
    ],
    model: "JR-ZDS01",
    vendor: "Girier",
    description: "1 gang mini switch",

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true }),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
