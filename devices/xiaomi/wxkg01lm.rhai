// Xiaomi WXKG01LM — Mi wireless switch
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_switch"):
// lumi_basic + lumi_action_WXKG01LM (native: hold / release detection with timers and the
// `hold_timeout` / `hold_timeout_expire` options).

device(#{
    zigbee_model: ["lumi.sensor_switch"],
    model: "WXKG01LM",
    vendor: "Xiaomi",
    description: "Mi wireless switch",
    white_label: [
        #{ vendor: "Xiaomi", model: "YTC4040GL" },
        #{ vendor: "Xiaomi", model: "YTC4006CN" },
        #{ vendor: "Xiaomi", model: "YTC4017CN" },
        #{ vendor: "Xiaomi", model: "ZHTZ02LM" },
    ],

    exposes: [
        e::battery(),
        e::action(["single", "double", "triple", "quadruple", "hold", "release", "many"]),
        e::battery_voltage(),
        e::power_outage_count(false),
    ],

    from_zigbee: [lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), lumi::fz_action_wxkg01lm()],

    extend: [quirk_checkin_interval("1_HOUR")],
});
