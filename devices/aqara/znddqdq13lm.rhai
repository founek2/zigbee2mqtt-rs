// Aqara ZNDDQDQ13LM — T1 light strip controller
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.dimmer.acn005").

device(#{
    zigbee_model: ["lumi.dimmer.acn005"],
    model: "ZNDDQDQ13LM",
    vendor: "Aqara",
    description: "T1 light strip controller",
    ota: true,

    extend: [
        lumi::light(#{ color_temp: true, color_temp_range: [154, 370], color: false, power_outage_memory: "enum" }),
        identify(),
        force_power_source("Mains (single phase)"),
        lumi::zigbee_ota(),
        lumi::dimming_range_min(),
        lumi::dimming_range_max(),
        lumi::off_on_duration(),
        lumi::on_off_duration(),
        lumi::transition_curve_curvature(),
    ],
});
