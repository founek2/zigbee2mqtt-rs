// Iris 3326-L — Motion and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/iris.ts, "3326-L").

device(#{
    zigbee_model: ["3326-L"],
    fingerprint: [
        // The IDs below are from ZHA (zhaquirks/centralite/cl_3305S.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "3326", manufacturer_name: "CentraLite" },
    ],
    model: "3326-L",
    vendor: "Iris",
    description: "Motion and temperature sensor",

    exposes: [
        e::occupancy(),
        e::battery_low(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::ias_occupancy_alarm_2(), fz::temperature(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],
});
