// Heiman HS2ESK-E — Smart in wall plug
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS2ESK-E").

device(#{
    zigbee_model: ["E_Socket", "E8331510SSZB_C1"],
    model: "HS2ESK-E",
    vendor: "Heiman",
    description: "Smart in wall plug",

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
        reporting::read_electrical_measurement_multiplier_divisors(#{ endpoint: 1 }),
        reporting::rms_voltage(#{ endpoint: 1 }),
        reporting::rms_current(#{ endpoint: 1 }),
        reporting::active_power(#{ endpoint: 1 }),
    ],
});
