// CASAIA CTHS-317-ET — Remote temperature probe on cable
// Port of the zigbee-herdsman-converters definition (src/devices/casaia.ts, "CTHS-317-ET").

device(#{
    zigbee_model: ["CTHS317ET"],
    model: "CTHS-317-ET",
    vendor: "CASAIA",
    description: "Remote temperature probe on cable",

    exposes: [
        e::temperature(),
        e::battery_low(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 3 }),
        zcl::bind("genPowerCfg", #{ endpoint: 3 }),
        reporting::temperature(#{ endpoint: 3 }),
        reporting::battery_voltage(#{ endpoint: 3 }),
        reporting::battery_percentage_remaining(#{ endpoint: 3 }),
    ],
});
