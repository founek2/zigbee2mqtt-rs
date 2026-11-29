// Tuya TS0111_valve — Smart water/gas valve
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0111_valve").

device(#{
    fingerprint: [
        #{ model_id: "TS0111", manufacturer_name: "_TYZB01_ymcdbl3u" },
    ],
    model: "TS0111_valve",
    vendor: "Tuya",
    description: "Smart water/gas valve",
    white_label: [
        #{ vendor: "Tuya", model: "SM-AW713Z" },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ indicator_mode: true }),
    ],
});
