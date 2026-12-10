// Hive SLB2 — Signal booster
// Port of the zigbee-herdsman-converters definition (src/devices/hive.ts, "SLB2").

device(#{
    zigbee_model: ["SLB2"],
    model: "SLB2",
    vendor: "Hive",
    description: "Signal booster",

    from_zigbee: [fz::linkquality_from_basic()],
    poll: [#{ interval: 1800, actions: [zcl::read("genBasic", ["zclVersion"])] }],
});
