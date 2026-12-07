// Tuya TS0726_1_gang — 1 gang switch with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_1_gang").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_l8bfzlcd" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_ovbvmhiq" },
    ],
    model: "TS0726_1_gang",
    vendor: "Tuya",
    description: "1 gang switch with neutral wire",

    exposes: [
        e::switch_(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]),
        e::action(["scene_1"]),
    ],

    from_zigbee: [fz::on_off(), tuya::fz_power_on_behavior_2(), local::fz_ts0726_action()],
    to_zigbee: [tz::on_off(), tuya::tz_power_on_behavior_2(), local::tz_ts0726_switch_mode()],

    extend: [
        tuya::base(),
        enum_lookup(#{ name: "indicator_mode", lookup: [["none", 0], ["relay", 1], ["pos", 2]], cluster: "genOnOff", attribute: #{ id: 32769, type: 48 }, description: "Mode of the indicator light" }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
