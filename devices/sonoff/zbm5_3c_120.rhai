// SONOFF ZBM5-3C-120 — Zigbee Smart three-channel wall switch (type 120)
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// herdsman attaches genOnOff as output cluster of each relay endpoint (the toggle commands
// of the switch come from there) before binding.

device(#{
    zigbee_model: ["ZBM5-3C-120", "ZBM5-3C-80/86"],
    white_label: [
        #{ model: "ZBM5-3C-80/86", vendor: "SONOFF", description: "Zigbee Smart three-channel wall switch (type 80/86)", fingerprint: [#{ model_id: "ZBM5-3C-80/86" }] },
    ],
    model: "ZBM5-3C-120",
    vendor: "SONOFF",
    description: "Zigbee Smart three-channel wall switch (type 120)",
    ota: true,
    exposes: [],
    extend: [
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        commands_on_off(#{ commands: ["toggle"], endpoint_names: ["l1", "l2", "l3"], bind: false }),
        on_off(#{ endpoint_names: ["l1", "l2", "l3"] }),
        sonoff::ewelink_cluster(),
        enum_lookup(#{
            name: "device_work_mode",
            lookup: [["Zigbee end device", 0], ["Zigbee router", 1]],
            cluster: sonoff::CLUSTER,
            attribute: "deviceWorkMode",
            description: "The device runs as a Zigbee End device or Zigbee router.",
            access: "STATE_GET",
        }),
        binary(#{
            name: "network_indicator",
            cluster: sonoff::CLUSTER,
            attribute: "networkLed",
            description: "Network indicator settings, turn off/on the blue online status network indicator.",
            value_off: [false, 0],
            value_on: [true, 1],
            entity_category: "config",
        }),
        sonoff::detach_relay_mode_control(3),
    ],
    configure: [
        zcl::attach_output_cluster("genOnOff", #{ endpoint: 1 }),
        zcl::attach_output_cluster("genOnOff", #{ endpoint: 2 }),
        zcl::attach_output_cluster("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind(sonoff::CLUSTER, #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 1, 1800, 0, #{ endpoint: 1 }),
        zcl::read("genOnOff", [0x0000, 0x4003], #{ endpoint: 1 }),
        zcl::read(sonoff::CLUSTER, [0x0010, 0x0018, 0x0019], #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::report("genOnOff", "onOff", 1, 1805, 0, #{ endpoint: 2 }),
        zcl::read("genOnOff", [0x0000, 0x4003], #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::report("genOnOff", "onOff", 1, 1810, 0, #{ endpoint: 3 }),
        zcl::read("genOnOff", [0x0000, 0x4003], #{ endpoint: 3 }),
    ],
});
