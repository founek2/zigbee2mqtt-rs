// Schneider Electric EER40030 — Zigbee smart plug with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EER40030").

device(#{
    zigbee_model: ["EH-ZB-SPD-V2"],
    model: "EER40030",
    vendor: "Schneider Electric",
    description: "Zigbee smart plug with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
    ],

    from_zigbee: [fz::on_off(), fz::metering()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 11 }),
        zcl::bind("seMetering", #{ endpoint: 11 }),
        reporting::on_off(#{ endpoint: 11 }),
        reporting::read_metering_multiplier_divisor(#{ endpoint: 11 }),
        reporting::instantaneous_demand(#{ endpoint: 11 }),
        zcl::write("genBasic", 57424, "bool", 1, #{ endpoint: 11 }),
    ],
});
