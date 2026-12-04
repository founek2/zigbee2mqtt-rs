// Tuya TS0041A — Wireless switch with 1 button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0041A").

device(#{
    zigbee_model: ["TS0041A"],
    model: "TS0041A",
    vendor: "Tuya",
    description: "Wireless switch with 1 button",
    white_label: [
        #{ vendor: "Cleverio", model: "SB100", description: "Wireless switch with 1 button", fingerprint: [#{ manufacturer_name: "_TYZB01_4qw4rl1u" }] },
        #{ vendor: "Marmitek", model: "Push_ME", description: "Wireless switch with 1 button", fingerprint: [#{ manufacturer_name: "_TYZB01_1xktopx6" }] },
    ],

    exposes: [
        e::battery(),
        e::battery_voltage(),
        e::action(["single", "double", "hold"]),
    ],

    from_zigbee: [tuya::fz_on_off_action(), fz::battery()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
