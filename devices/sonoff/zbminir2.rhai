// SONOFF ZBMINIR2 — Zigbee smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// Generic attribute extends (binary / numeric) on SONOFF's customClusterEwelink.

fn ewelink_binary(name, attribute, description, on, off) {
    binary(#{
        name: name, cluster: sonoff::CLUSTER, attribute: attribute, description: description,
        entity_category: "config", value_on: [true, on], value_off: [false, off],
    })
}

device(#{
    zigbee_model: ["ZBMINIR2", "MINI-ZBD"],
    model: "ZBMINIR2",
    vendor: "SONOFF",
    description: "Zigbee smart switch",
    ota: true,
    white_label: [#{ vendor: "SONOFF", model: "MINI-ZBD", fingerprint: [#{ model_id: "MINI-ZBD", manufacturer_name: "SONOFF" }] }],

    extend: [
        on_off(#{ configure_reporting: false }),
        sonoff::ewelink_cluster(),
        ewelink_binary("network_indicator", "networkLed", "Network indicator Settings, turn off/turn on the online network indicator.", 1, 0),
        ewelink_binary("turbo_mode", "radioPower", "Enable/disable Radio power turbo mode", 0x14, 0x09),
        ewelink_binary("delayed_power_on_state", "delayedPowerOnState", "Delayed Power-on State", 1, 0),
        numeric(#{
            name: "delayed_power_on_time",
            cluster: sonoff::CLUSTER,
            attribute: "delayedPowerOnTime",
            description: "Delayed Power-on time",
            entity_category: "config",
            value_min: 0.5,
            value_max: 3599.5,
            value_step: 0.5,
            unit: "seconds",
            scale: 2,
        }),
        ewelink_binary("detach_relay_mode", "detachRelayMode", "Enable/Disable detach relay mode", 1, 0),
        sonoff::external_switch_trigger_mode(),
        sonoff::inching_control_set(),
        // double_click / long_press / switch_on / switch_off need firmware >= 1.1.0
        sonoff::external_switch_actions(#{ min_version: "1.1.0", model_id: "ZBMINIR2" }),
    ],

    configure: [
        zcl::bind("genOnOff"),
        zcl::bind(sonoff::CLUSTER),
        zcl::report("genOnOff", "onOff", 1, 1800, 0),
        zcl::read(sonoff::CLUSTER, ["externalTriggerMode"]),
    ],
});
