// Repenic Ltd. RD-250ZG — Dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/repenic_ltd.ts, "RD-250ZG").

device(#{
    zigbee_model: ["RD-250ZG"],
    model: "RD-250ZG",
    vendor: "Repenic Ltd.",
    description: "Dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        numeric(#{ name: "min_brightness", cluster: "genLevelCtrl", attribute: #{ id: 40960, type: 32 }, description: "Minimum brightness (≈1–99%)", value_min: 1, value_max: 99 }),
        numeric(#{ name: "max_brightness", cluster: "genLevelCtrl", attribute: #{ id: 40963, type: 32 }, description: "Maximum brightness (≈1–100%)", value_min: 1, value_max: 100 }),
        numeric(#{ name: "start_brightness", cluster: "genLevelCtrl", attribute: #{ id: 17, type: 32 }, description: "Default brightness at power-on/startup (0-254)", value_min: 0, value_max: 254 }),
        binary(#{ name: "boost", cluster: "genLevelCtrl", attribute: #{ id: 40964, type: 32 }, description: "Boost function", value_on: ["ON", 1], value_off: ["OFF", 0] }),
        enum_lookup(#{ name: "dimming_mode", cluster: "genLevelCtrl", attribute: #{ id: 45056, type: 48 }, description: "Dimming mode", lookup: [["Leading edge", 0], ["Trailing edge", 1]] }),
        numeric(#{ name: "default_move_rate", cluster: "genLevelCtrl", attribute: #{ id: 20, type: 32 }, description: "Default Move Rate", value_min: 1, value_max: 10 }),
    ],
});
