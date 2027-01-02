// SmartThings 3315-G — Water sensor
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "3315-G").

device(#{
    zigbee_model: ["3315-G"],
    fingerprint: [
        // The IDs below are from ZHA (zhaquirks/centralite/ias.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "3315", manufacturer_name: "CentraLite" },
    ],
    model: "3315-G",
    vendor: "SmartThings",
    description: "Water sensor",

    exposes: [
        e::temperature(),
        e::water_leak(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
    ],

    from_zigbee: [fz::temperature(), fz::ias_water_leak_alarm_1(), fz::battery(#{ voltage_to_percentage: #{ min: 2500, max: 3000 } })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
