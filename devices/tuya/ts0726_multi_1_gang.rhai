// Tuya TS0726_multi_1_gang — Multi 1 gang switch with backlight
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_multi_1_gang").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_9vcekkp1" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_m4ah6bcz" },
    ],
    model: "TS0726_multi_1_gang",
    vendor: "Tuya",
    description: "Multi 1 gang switch with backlight",

    exposes: [
        e::switch_(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]),
        e::binary("backlight_mode", access::STATE_SET, "ON", "OFF").with_description("Mode of the backlight").with_category("config"),
        e::action(["scene_1"]),
    ],

    from_zigbee: [fz::on_off(), tuya::fz_power_on_behavior_2(), local::fz_ts0726_action()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_2(), local::tz_ts0726_switch_mode(), tuya::tz_backlight_indicator_mode_2()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
