// Aqara WS-K05E — Dimmer Switch H2 US
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.agl007").

fn setting(name, id, extra) {
    let m = #{
        name: name,
        cluster: "manuSpecificLumi",
        attribute: #{ id: id, type: 0x20 },
        manufacturer_code: lumi::MANUFACTURER_CODE,
    };
    m += extra;
    m
}

device(#{
    zigbee_model: ["lumi.switch.agl007"],
    model: "WS-K05E",
    vendor: "Aqara",
    description: "Dimmer Switch H2 US",
    ota: true,
    multi_endpoint: true,
    multi_endpoint_skip: ["state", "brightness", "level_config"],

    extend: [
        lumi::manu_specific_cluster(),
        lumi::light(#{
            effect: false,
            power_on_behavior: false,
            power_outage_count: true,
            device_temperature: true,
            configure_reporting: true,
            level_config: #{ features: ["execute_if_off", "on_transition_time", "off_transition_time", "on_level"] },
        }),
        device_endpoints(#{ endpoints: [["power", 1], ["bright", 2], ["dim", 3], ["21", 21], ["71", 71], ["72", 72]] }),
        lumi::zigbee_ota(),
        lumi::prevent_leave(),
        lumi::prevent_reset(),
        bind_cluster(#{ cluster: "genOnOff", cluster_type: "input" }),
        bind_cluster(#{ cluster: "genLevelCtrl", cluster_type: "input" }),
        bind_cluster(#{ cluster: "manuSpecificLumi", cluster_type: "input" }),
        lumi::power(),
        lumi::electricity_meter(),
        lumi::led_indicator(),
        lumi::flip_indicator_light(),
        lumi::switch_mode(),
        lumi::set_event_mode(),
        lumi::operation_mode(#{
            description: "Decoupled mode for the load relay (decoupling power disables bright/dim buttons)",
            endpoint_name: "power",
        }),
        lumi::operation_mode(#{
            description: "Decoupled mode for the brightness up button (disabled when power is decoupled)",
            endpoint_name: "bright",
        }),
        lumi::operation_mode(#{
            description: "Decoupled mode for the brightness down button (disabled when power is decoupled)",
            endpoint_name: "dim",
        }),
        lumi::power_on_behavior(),
        lumi::action(#{
            action_lookup: [["hold", 0], ["single", 1], ["double", 2], ["release", 255]],
            endpoint_names: ["power", "bright", "dim"],
        }),
        lumi::multi_click(#{ description: "Multi-click mode for power button", endpoint_name: "power" }),
        lumi::multi_click(#{ description: "Multi-click mode for brightness up button", endpoint_name: "bright" }),
        lumi::multi_click(#{ description: "Multi-click mode for brightness down button", endpoint_name: "dim" }),
        enum_lookup(setting("phase", 0x030a, #{
            lookup: [["forward", 0], ["reverse", 1]],
            description: "Dimming phase",
        })),
        numeric(setting("min_brightness", 0x0515, #{
            value_min: 0,
            value_max: 99,
            unit: "%",
            access: access::STATE_SET,
            description: "Minimum brightness level",
            entity_category: "config",
        })),
        numeric(setting("max_brightness", 0x0516, #{
            value_min: 1,
            value_max: 100,
            unit: "%",
            access: access::STATE_SET,
            description: "Maximum brightness level",
            entity_category: "config",
        })),
    ],
});
