// ShinaSystem ISM300Z3 — SiHAS IOT smart inner switch 3 gang
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "ISM300Z3").

device(#{
    zigbee_model: ["ISM300Z3"],
    model: "ISM300Z3",
    vendor: "ShinaSystem",
    description: "SiHAS IOT smart inner switch 3 gang",

    extend: [
        on_off(#{ endpoint_names: ["l1", "l2", "l3"], power_on_behavior: false }),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2], ["l3", 3]] }),
        enum_lookup(#{ name: "operation_mode", lookup: [["auto", 0], ["push", 1], ["latch", 2]], cluster: "genOnOff", attribute: #{ id: 36864, type: 32 }, description: "switch type: \"auto\" - toggle by S/W, \"push\" - for momentary S/W, \"latch\" - sync S/W.", endpoint_name: "l1" }),
        enum_lookup(#{ name: "rf_pairing", lookup: [["none", 0], ["l1", 1], ["l2", 2], ["l3", 3]], cluster: "genOnOff", attribute: #{ id: 36865, type: 32 }, description: "Enable RF pairing mode each button l1, l2, l3. It is supported only in repeat mode.", endpoint_name: "l1" }),
        enum_lookup(#{ name: "switch_3way_mode", lookup: [["disable", 0], ["enable", 1]], cluster: "genOnOff", attribute: #{ id: 36879, type: 32 }, description: "If the 3-way switch setting is enabled, the 1st and 3rd switches are used. At this time, connect the remote switch to SW3.", endpoint_name: "l1" }),
    ],
});
