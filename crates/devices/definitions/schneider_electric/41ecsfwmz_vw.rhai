// Schneider Electric 41ECSFWMZ-VW — Wiser 40/300-Series Module AC Fan Controller
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "41ECSFWMZ-VW").

device(#{
    zigbee_model: ["CHFAN/SWITCH/1"],
    model: "41ECSFWMZ-VW",
    vendor: "Schneider Electric",
    description: "Wiser 40/300-Series Module AC Fan Controller",
    ota: true,

    exposes: [
        e::fan().with_state("fan_state").with_modes(["off", "low", "medium", "high", "on"]),
    ],

    from_zigbee: [fz::fan()],
    to_zigbee: [#{ key: ["fan_mode", "fan_state"], convert_set: |key, value, meta| { assert_string(value); tz::fan_mode().convert_set(key, if value.to_lower() == "on" { "low" } else { value }, meta) }, convert_get: |key, meta| [zcl::read("hvacFanCtrl", ["fanMode"])] }],

    extend: [
        custom_cluster("manuSpecificSchneiderFanSwitchConfiguration", 64516, #{ "ledIndication": #{ id: 2, type: 32, write: true, max: 255 }, "ledOrientation": #{ id: 96, type: 32, write: true, max: 255 } }, #{ manufacturer_code: 4190 }),
        enum_lookup(#{ name: "indicator_mode", lookup: [["always_on", 3], ["on_with_timeout_but_as_locator", 4], ["on_with_timeout", 5]], cluster: "manuSpecificSchneiderFanSwitchConfiguration", attribute: "ledIndication", description: "Set Indicator Mode." }),
        enum_lookup(#{ name: "indicator_orientation", lookup: [["horizontal_left", 2], ["horizontal_right", 0], ["vertical_top", 3], ["vertical_bottom", 1]], cluster: "manuSpecificSchneiderFanSwitchConfiguration", attribute: "ledOrientation", description: "Set Indicator Orientation." }),
    ],

    configure: [
        zcl::bind("hvacFanCtrl", #{ endpoint: 7 }),
        reporting::fan_mode(#{ endpoint: 7 }),
    ],
});
