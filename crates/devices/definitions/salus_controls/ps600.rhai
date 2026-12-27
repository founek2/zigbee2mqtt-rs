// Salus Controls PS600 — Pipe temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/salus_controls.ts, "PS600").

device(#{
    zigbee_model: ["SS909ZB", "PS600"],
    model: "PS600",
    vendor: "Salus Controls",
    description: "Pipe temperature sensor",
    ota: true,

    exposes: [
        e::battery(),
        e::temperature(),
    ],

    from_zigbee: [fz::temperature(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 9 }),
        zcl::bind("genPowerCfg", #{ endpoint: 9 }),
        reporting::temperature(#{ endpoint: 9 }),
        reporting::battery_voltage(#{ endpoint: 9 }),
    ],
});
