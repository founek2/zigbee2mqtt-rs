// SONOFF MINI-ZB2GS-L — Zigbee dual-channel smart switch
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

import "local";

device(#{
    zigbee_model: ["MINI-ZB2GS-L"],
    model: "MINI-ZB2GS-L",
    vendor: "SONOFF",
    description: "Zigbee dual-channel smart switch",
    exposes: [],
    ota: true,
    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        sonoff::external_switch_actions(#{ min_version: "1.0.5", model_id: "MINI-ZB2GS-L", endpoint_names: ["l1", "l2"] }),
        on_off(#{ endpoint_names: ["l1", "l2"] }),
        sonoff::ewelink_cluster(),
        sonoff::external_switch_trigger_mode(#{ endpoint_names: ["l1", "l2"] }),
        sonoff::detach_relay_mode_control(2),
        local::delayed_power_on_state(1, "l1"),
        local::delayed_power_on_state(2, "l2"),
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
        zcl::read(sonoff::CLUSTER, [0x0014, 0x0015, 0x0016], #{ endpoint: 2 }),
        zcl::report(sonoff::CLUSTER, "externalTriggerMode", 0, 3600, 1, #{ endpoint: 2 }),
    ],
});
