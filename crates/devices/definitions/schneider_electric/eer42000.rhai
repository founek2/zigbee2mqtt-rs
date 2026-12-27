// Schneider Electric EER42000 — Zigbee load actuator with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "EER42000").

device(#{
    zigbee_model: ["EH-ZB-LMACT"],
    model: "EER42000",
    vendor: "Schneider Electric",
    description: "Zigbee load actuator with power meter",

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
    ],
});
