// Aqara KD-R01D — Dimmer switch H2 EU
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.agl011").

fn setting(name, id, type_, extra) {
    let m = #{
        name: name,
        cluster: "manuSpecificLumi",
        attribute: #{ id: id, type: type_ },
        manufacturer_code: lumi::MANUFACTURER_CODE,
    };
    m += extra;
    m
}

device(#{
    zigbee_model: ["lumi.switch.agl011"],
    model: "KD-R01D",
    vendor: "Aqara",
    description: "Dimmer switch H2 EU",
    ota: true,

    exposes: [e::device_temperature()],

    extend: [
        lumi::manu_specific_cluster(),
        lumi::zigbee_ota(),
        lumi::prevent_leave(),
        bind_cluster(#{ cluster: "genOnOff", cluster_type: "input" }),
        bind_cluster(#{ cluster: "genLevelCtrl", cluster_type: "input" }),
        lumi::power(),
        lumi::electricity_meter(),
        lumi::led_indicator(),
        lumi::flip_indicator_light(),
        lumi::power_on_behavior(),
        light(#{
            power_on_behavior: false,
            level_config: #{ features: ["execute_if_off", "on_transition_time", "off_transition_time"] },
        }),
        lumi::knob_rotation(#{ with_button_state: true, pressed_endpoint: 72 }),
        lumi::operation_mode(#{ description: "Decoupled mode for knob" }),
        lumi::action(#{ action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]] }),
        lumi::multi_click(),
        lumi::switch_mode(),
        enum_lookup(setting("event_mode", 0x0009, 0x20, #{
            lookup: [["command", 0], ["event", 1]],
            description: "Aqara command/event mode",
            entity_category: "config",
        })),
        enum_lookup(setting("sensitivity", 0x0234, 0x21, #{
            lookup: [["low", 720], ["medium", 360], ["high", 180]],
            description: "Rotation sensitivity",
        })),
        enum_lookup(setting("phase", 0x030a, 0x20, #{
            lookup: [["forward", 0], ["reverse", 1]],
            description: "Dimming phase",
        })),
        numeric(setting("min_brightness", 0x0515, 0x20, #{
            value_min: 0,
            value_max: 99,
            unit: "%",
            description: "Minimum brightness level",
        })),
        numeric(setting("max_brightness", 0x0516, 0x20, #{
            value_min: 1,
            value_max: 100,
            unit: "%",
            description: "Maximum brightness level",
        })),
    ],
});
