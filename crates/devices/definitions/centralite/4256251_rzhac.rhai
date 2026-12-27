// Centralite 4256251-RZHAC — White Swiss power outlet switch with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/centralite.ts, "4256251-RZHAC").

device(#{
    zigbee_model: ["4256251-RZHAC"],
    model: "4256251-RZHAC",
    vendor: "Centralite",
    description: "White Swiss power outlet switch with power meter",

    exposes: [
        e::switch_(),
        e::power(),
        e::voltage(),
        e::current(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
    ],
});
