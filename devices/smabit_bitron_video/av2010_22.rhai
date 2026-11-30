// SMaBiT (Bitron Video) AV2010/22 — Professional motion detector
// Port of the zigbee-herdsman-converters definition (src/devices/bitron.ts, "AV2010/22").

device(#{
    zigbee_model: ["AV2010/22", "902010/22", "IR_00.00.03.12TC"],
    model: "AV2010/22",
    vendor: "SMaBiT (Bitron Video)",
    description: "Professional motion detector",
    white_label: [
        #{ vendor: "ClimaxTechnology", model: "IR-9ZBS-SL" },
    ],

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::tamper(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_1_with_timeout()],
});
