// SONOFF MINI-ZB2GS — Zigbee dual-channel smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// herdsman's configure reads the delayed power on attributes of channel 2 from endpoint 1
// (as written there); kept as is.

fn delayed_power_on_state(channel, endpoint) {
    binary(#{
        name: `delayed_power_on_state_channel_${channel}`,
        cluster: sonoff::CLUSTER,
        attribute: "delayedPowerOnState",
        description: `Delayed Power-on State(Channel ${channel})`,
        entity_category: "config",
        value_off: [false, 0],
        value_on: [true, 1],
        endpoint_name: endpoint,
    })
}

device(#{
    zigbee_model: ["MINI-ZB2GS"],
    model: "MINI-ZB2GS",
    vendor: "SONOFF",
    description: "Zigbee dual-channel smart switch",
    exposes: [],
    ota: true,
    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        commands_on_off(#{ commands: ["toggle"], endpoint_names: ["l1", "l2"] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        sonoff::ewelink_cluster(),
        sonoff::external_switch_trigger_mode(#{ endpoint_names: ["l1", "l2"] }),
        sonoff::detach_relay_mode_control(2),
        sonoff::inching_control_set(#{ endpoint_names: ["l1", "l2"] }),
        binary(#{
            name: "network_indicator",
            cluster: sonoff::CLUSTER,
            attribute: "networkLed",
            description: "Network indicator settings, turn off/on the blue online status network indicator.",
            value_off: [false, 0],
            value_on: [true, 1],
            entity_category: "config",
        }),
        binary(#{
            name: "turbo_mode",
            cluster: sonoff::CLUSTER,
            attribute: "radioPower",
            description: "Enable/disable Radio power turbo mode",
            entity_category: "config",
            value_off: [false, 0x09],
            value_on: [true, 0x14],
        }),
        delayed_power_on_state(1, "l1"),
        delayed_power_on_state(2, "l2"),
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
            endpoint_names: ["l1", "l2"],
        }),
        sonoff::programmable_stepper_sequence(["1", "2", "3", "4"]),
    ],
    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind(sonoff::CLUSTER, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 1, 1800, 0, #{ endpoint: 1 }),
        zcl::read("genOnOff", [0x0000, 0x4003], #{ endpoint: 1 }),
        zcl::read(sonoff::CLUSTER, [0x0014, 0x0015, 0x0016, 0x0019], #{ endpoint: 1 }),
        zcl::report(sonoff::CLUSTER, "externalTriggerMode", 0, 3600, 1, #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind(sonoff::CLUSTER, #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 1, 1800, 0, #{ endpoint: 2 }),
        zcl::read("genOnOff", [0x0000, 0x4003], #{ endpoint: 2 }),
        zcl::read(sonoff::CLUSTER, [0x0014, 0x0015, 0x0016], #{ endpoint: 1 }),
        zcl::report(sonoff::CLUSTER, "externalTriggerMode", 0, 3600, 1, #{ endpoint: 2 }),
    ],
});
