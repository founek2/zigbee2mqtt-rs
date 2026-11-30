// AVATTO ZOT60 — Smart Plug
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZOT60").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3218_pfnjjx6a" },
        #{ model_id: "TS011F", manufacturer_name: "_TZ3218_fv20refe" },
    ],
    model: "ZOT60",
    vendor: "AVATTO",
    description: "Smart Plug",
    white_label: [
        #{ vendor: "pcblab.io", model: "ZOT60-RF", description: "Smart plug", fingerprint: [#{ manufacturer_name: "_TZ3218_o1slgs0r" }] },
    ],

    exposes: [
        e::switch_().set_access("state", access::STATE_SET),
        e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1),
        e::power(),
        e::current(),
        e::voltage(),
        e::numeric("energy", access::STATE_SET).with_unit("kWh").with_description("Sum of consumed energy").with_value_min(0).with_value_max(100000).with_value_step(0.1),
        e::enum_("power_on_behavior", access::STATE_SET, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::binary("backlight_mode", access::ALL, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true }),
        tuya::datapoints([
            [1, "state", "onOff"],
            [9, "countdown", "countdown"],
            [17, "energy", "divideBy1000"],
            [18, "current", "divideBy1000"],
            [19, "power", "divideBy10"],
            [20, "voltage", "divideBy10"],
            [27, "power_on_behavior", "powerOnBehaviorEnum"],
            [101, "backlight_mode", "onOff"],
        ]),
    ],
});
