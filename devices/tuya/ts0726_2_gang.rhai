// Tuya TS0726_2_gang — 2 gang switch with neutral wire
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0726_2_gang").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_1s0vfmtv" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_gdwja9a7" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3002_u7d3nes3" },
        #{ model_id: "TS0726", manufacturer_name: "_TZ3000_icoxotza" },
    ],
    model: "TS0726_2_gang",
    vendor: "Tuya",
    description: "2 gang switch with neutral wire",
    endpoints: #{ l1: 1, l2: 2 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_endpoint("l1"),
        e::switch_().with_endpoint("l2"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l1"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config").with_endpoint("l2"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_endpoint("l1"),
        e::enum_("switch_mode", access::STATE_SET, ["switch", "scene"]).with_endpoint("l2"),
        e::action(["scene_1", "scene_2"]),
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
        zcl::bind("genOnOff", #{ endpoint: 2 }),
    ],
});
