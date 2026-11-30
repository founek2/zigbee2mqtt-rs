// Tuya TS110E_2gang_1 — 2 channel dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS110E_2gang_1").

device(#{
    fingerprint: [
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_wdexaypg" },
    ],
    model: "TS110E_2gang_1",
    vendor: "Tuya",
    description: "2 channel dimmer",

    exposes: [
        e::numeric("min_brightness", access::ALL).with_description("Minimum light brightness").with_value_min(1).with_value_max(255).with_endpoint("l1"),
        e::numeric("max_brightness", access::ALL).with_description("Maximum light brightness").with_value_min(1).with_value_max(255).with_endpoint("l1"),
        e::numeric("min_brightness", access::ALL).with_description("Minimum light brightness").with_value_min(1).with_value_max(255).with_endpoint("l2"),
        e::numeric("max_brightness", access::ALL).with_description("Maximum light brightness").with_value_min(1).with_value_max(255).with_endpoint("l2"),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config").with_endpoint("l1"),
        e::enum_("switch_type", access::ALL, ["toggle", "state", "momentary"]).with_description("Type of the switch").with_category("config").with_endpoint("l2"),
    ],

    from_zigbee: [tuya::fz_power_on_behavior_1(), tuya::fz_ts110e_switch_type(), tuya::fz_ts110e()],
    to_zigbee: [tuya::tz_ts110e_light_onoff_brightness(), tuya::tz_power_on_behavior_1(), tuya::tz_ts110e_options()],

    extend: [
        tuya::base(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        light(#{ power_on_behavior: false, endpoint_names: ["l1", "l2"], configure_reporting: true }),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
    ],
});
