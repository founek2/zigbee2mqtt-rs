// Ekaza EKAC-T3095Z — 1 channel dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "EKAC-T3095Z").

device(#{
    fingerprint: [
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_ysfo0wla" },
    ],
    model: "EKAC-T3095Z",
    vendor: "Ekaza",
    description: "1 channel dimmer",

    exposes: [
        e::light().with_brightness().with_min_brightness().with_max_brightness(),
        e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
    ],

    from_zigbee: [tuya::fz_ts110e(), tuya::fz_power_on_behavior_1(), fz::on_off()],
    to_zigbee: [tuya::tz_ts110e_onoff_brightness(), tuya::tz_ts110e_options(), tuya::tz_power_on_behavior_1(), tz::light_brightness_move()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
