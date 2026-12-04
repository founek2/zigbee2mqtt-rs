// Tuya TS0042 — Wireless switch with 2 buttons
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0042").

device(#{
    zigbee_model: ["TS0042"],
    model: "TS0042",
    vendor: "Tuya",
    description: "Wireless switch with 2 buttons",
    white_label: [
        #{ vendor: "Smart9", model: "S9TSZGB" },
        #{ vendor: "Lonsonho", model: "TS0042" },
        #{ vendor: "ClickSmart+", model: "CSPGM2075PW" },
        #{ vendor: "Marmitek", model: "Push_LO", description: "Smart switch", fingerprint: [#{ manufacturer_name: "_TZ3000_dfgbtub0" }] },
        #{ vendor: "Moes", model: "ZT-YK02", description: "Wireless switch with 2 buttons", fingerprint: [#{ manufacturer_name: "_TZ3000_cllghx1k" }] },
    ],

    exposes: [
        e::battery(),
        e::action(["1_single", "1_double", "1_hold", "2_single", "2_double", "2_hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
