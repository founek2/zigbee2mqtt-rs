// Vimar 14593 — 16A outlet IoT connected
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "14593").

device(#{
    zigbee_model: ["Mains_Power_Outlet_v1.0"],
    model: "14593",
    vendor: "Vimar",
    description: "16A outlet IoT connected",

    exposes: [
        e::switch_(),
        e::power(),
    ],

    from_zigbee: [fz::on_off(), fz::electrical_measurement()],
    to_zigbee: [tz::on_off()],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 10 }),
        zcl::bind("haElectricalMeasurement", #{ endpoint: 10 }),
    ],
});
