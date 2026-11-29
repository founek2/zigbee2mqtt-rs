// Tuya TS0501B — Zigbee light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0501B").

device(#{
    zigbee_model: ["TS0501B"],
    model: "TS0501B",
    vendor: "Tuya",
    description: "Zigbee light",
    white_label: [
        #{ vendor: "MiBoxer", model: "FUT036Z", description: "Single color LED controller", fingerprint: [#{ manufacturer_name: "_TZ3210_dxroobu3" }, #{ manufacturer_name: "_TZ3210_dbilpfqk" }] },
        #{ vendor: "Mercator Ikuü", model: "SMFL20W-ZB", description: "Ridley Floodlight", fingerprint: [#{ manufacturer_name: "_TZ3000_juq7i1fr" }] },
    ],

    extend: [
        tuya::light(#{ do_not_disturb: true, move_to_level_with_on_off_disable: #{ manufacturer_name: ["_TZ3218_ofguu6mz"] } }),
    ],
});
